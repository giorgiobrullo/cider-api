//! Exercises the state-changing v2 calls against a real Cider, then puts
//! everything back.
//!
//! Skipped unless `CIDER_BATTLE_TOKEN` is set. It replaces the queue and plays
//! music with the volume at zero, so use a Cider that is not in use. It never
//! touches the library, ratings, playlists or plugins.
#![cfg(feature = "events")]

use std::future::Future;
use std::time::{Duration, Instant};

use cider_api::v2::*;
use cider_api::{CiderClient, CiderError};

#[derive(Default)]
struct Report {
    passed: u32,
    failed: Vec<String>,
}

impl Report {
    fn check(&mut self, name: &str, ok: bool, detail: impl std::fmt::Debug) {
        if ok {
            self.passed += 1;
            eprintln!("ok    {name}");
        } else {
            eprintln!("FAIL  {name}: {detail:?}");
            self.failed.push(name.to_string());
        }
    }

    fn ok<T: std::fmt::Debug>(&mut self, name: &str, r: Result<T, CiderError>) -> Option<T> {
        self.check(name, r.is_ok(), r.as_ref().err());
        r.ok()
    }

    /// Poll until the condition holds
    async fn until<F: Future<Output = bool>>(&mut self, name: &str, mut f: impl FnMut() -> F) {
        let start = Instant::now();
        while !f().await {
            if start.elapsed() > Duration::from_secs(10) {
                return self.check(name, false, "timed out");
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        self.check(name, true, ());
    }
}

/// Change a setting, read it back, restore it
macro_rules! round_trip {
    ($r:ident, $audio:ident, $get:ident, $set:ident, $update:ident { $($field:ident: $change:expr),* }) => {
        if let Some(old) = $r.ok(stringify!($get), $audio.$get().await) {
            $(
                let new = $change(old.$field.clone());
                let update = $update { $field: Some(new.clone()), ..Default::default() };
                let name = concat!(stringify!($set), ".", stringify!($field));
                if let Some(state) = $r.ok(name, $audio.$set(&update).await) {
                    $r.check(&format!("{name} echoed"), state.$field == new, (&state.$field, &new));
                    let read = $audio.$get().await.map(|s| s.$field);
                    $r.check(&format!("{name} read back"), matches!(&read, Ok(v) if *v == new), (&read, &new));
                }
                let undo = $update { $field: Some(old.$field.clone()), ..Default::default() };
                $r.ok(&format!("{name} restored"), $audio.$set(&undo).await);
            )*
            let now = $audio.$get().await;
            let same = matches!(&now, Ok(now) if format!("{now:?}") == format!("{old:?}"));
            $r.check(concat!(stringify!($get), " as before"), same, (&now, &old));
        }
    };
}

async fn queue_ids(client: &CiderClient) -> Vec<String> {
    let page = client.v2().queue().list(0, 100).await;
    page.map(|p| p.items.into_iter().filter_map(|e| e.track.id).collect())
        .unwrap_or_default()
}

async fn playing(client: &CiderClient, id: &str) -> bool {
    let now = client.v2().playback().now_playing().await;
    let same = matches!(&now, Ok(Some(t)) if t.play_params.as_ref().is_some_and(|p| p.id == id));
    same && matches!(
        client.v2().playback().state().await,
        Ok(PlaybackState::Playing)
    )
}

async fn settings(r: &mut Report, client: &CiderClient) {
    let audio = client.v2().audio();
    round_trip!(
        r,
        audio,
        crossfade,
        set_crossfade,
        CrossfadeUpdate {
            enabled: |v: bool| !v,
            duration_sec: |v: f64| if v == 5.0 { 6.0 } else { 5.0 },
            skip_enabled: |v: bool| !v
        }
    );
    round_trip!(
        r,
        audio,
        automix,
        set_automix,
        AutomixUpdate {
            enabled: |v: bool| !v,
            vocal_guard: |v: bool| !v,
            tempo_align: |v: bool| !v
        }
    );
    round_trip!(
        r,
        audio,
        normalization,
        set_normalization,
        NormalizationUpdate {
            enabled: |v: bool| !v,
            target_lufs: |v: f64| if v == -14.0 { -16.0 } else { -14.0 }
        }
    );
    round_trip!(
        r,
        audio,
        radio_mode,
        set_radio_mode,
        RadioUpdate {
            amplify: |v: f64| if v == 0.5 { 0.6 } else { 0.5 },
            bandwidth_limit: |v: bool| !v
        }
    );
    round_trip!(
        r,
        audio,
        atmos,
        set_atmos,
        AtmosUpdate {
            binaural: |v: bool| !v
        }
    );
    // Written back unchanged: other values would capture other apps' sound
    if let Some(old) = r.ok("capture", audio.capture().await) {
        let same = CaptureUpdate {
            auto_enable: Some(old.auto_enable),
            ..Default::default()
        };
        let set = audio.set_capture(&same).await;
        let unavailable = matches!(&set, Err(e) if e.code() == Some("CAPABILITY_UNAVAILABLE"));
        r.check(
            "set_capture",
            set.is_ok() || (!old.supported && unavailable),
            &set,
        );
    }
    if let Some(old) = r.ok("listening_mode", audio.listening_mode().await) {
        for mode in [ListeningMode::Cozy, ListeningMode::Game, old.mode] {
            let set = audio.set_listening_mode(mode).await;
            let ok = matches!(&set, Ok(s) if s.mode == mode);
            r.check(&format!("set_listening_mode {mode:?}"), ok, &set);
        }
    }

    let playback = client.v2().playback();
    if let Ok(old) = playback.repeat().await {
        for mode in [RepeatMode::One, RepeatMode::All, RepeatMode::Off, old] {
            r.ok("set_repeat", playback.set_repeat(mode).await);
            let now = playback.repeat().await;
            r.check(
                &format!("repeat {mode:?}"),
                matches!(now, Ok(m) if m == mode),
                &now,
            );
        }
    }
    if let Ok(old) = playback.autoplay().await {
        for on in [!old, old] {
            r.ok("set_autoplay", playback.set_autoplay(on).await);
            r.check(
                "autoplay",
                matches!(playback.autoplay().await, Ok(v) if v == on),
                on,
            );
        }
    }
}

async fn music(r: &mut Report, client: &CiderClient) {
    let v2 = client.v2();
    let (playback, queue) = (v2.playback(), v2.queue());
    let options = SearchOptions {
        types: vec!["songs".into(), "albums".into()],
        limit: Some(5),
        ..Default::default()
    };
    // Accents, spaces and reserved characters have to survive the query
    let odd = v2
        .catalog()
        .search("Björk & Sigur Rós? 100%/#", &options)
        .await;
    r.ok("search with odd characters", odd);
    let Some(found) = r.ok("search", v2.catalog().search("daft punk", &options).await) else {
        return;
    };
    let ids = |kind: &str| -> Vec<String> {
        let list = found["results"][kind]["data"].as_array().cloned();
        let list = list.unwrap_or_default().into_iter();
        list.filter_map(|s| Some(s["id"].as_str()?.to_string()))
            .collect()
    };
    let (songs, albums) = (ids("songs"), ids("albums"));
    if songs.len() < 4 || albums.is_empty() {
        return r.check("search results", false, (&songs, &albums));
    }

    r.ok("play_item", playback.play_item("songs", &songs[0]).await);
    r.until("play_item plays", || playing(client, &songs[0]))
        .await;
    // One at a time: Cider confirms before the item is in the queue
    r.ok("add_later", queue.add_later("songs", &songs[1]).await);
    r.until("first added", || async {
        queue_ids(client).await.len() == 2
    })
    .await;
    r.ok("add_later 2", queue.add_later("songs", &songs[2]).await);
    r.until("second added", || async {
        queue_ids(client).await.len() == 3
    })
    .await;
    r.ok("add_next", queue.add_next("songs", &songs[3]).await);
    let order = [&songs[0], &songs[3], &songs[1], &songs[2]];
    r.until("queue order", || async {
        queue_ids(client).await.iter().eq(order)
    })
    .await;
    eprintln!(
        "      queue {:?}, expected {order:?}",
        queue_ids(client).await
    );
    r.ok("v1 get_queue", client.get_queue().await);

    r.ok("move_item", queue.move_item(3, 1).await);
    let order = [&songs[0], &songs[2], &songs[3], &songs[1]];
    r.until("moved", || async {
        queue_ids(client).await.iter().eq(order)
    })
    .await;
    r.ok("remove", queue.remove(2).await);
    let order = [&songs[0], &songs[2], &songs[1]];
    r.until("removed", || async {
        queue_ids(client).await.iter().eq(order)
    })
    .await;
    let bad = queue.remove(999).await;
    r.check("remove out of range is an error", bad.is_err(), &bad);
    r.ok("next", playback.next().await);
    r.until("went forward", || playing(client, &songs[2])).await;
    r.ok("previous", playback.previous(true).await);
    r.until("went back", || playing(client, &songs[0])).await;
    r.ok("jump", queue.jump(2).await);
    r.until("jumped", || playing(client, &songs[1])).await;

    r.ok("toggle", playback.toggle().await);
    r.until("toggled off", || async {
        matches!(playback.state().await, Ok(PlaybackState::Paused))
    })
    .await;
    r.ok("toggle", playback.toggle().await);
    r.until("toggled on", || async {
        matches!(playback.state().await, Ok(PlaybackState::Playing))
    })
    .await;
    r.ok("seek", playback.seek(60.5).await);
    r.until("sought", || async {
        matches!(playback.time().await, Ok(t) if (60.0..66.0).contains(&t.current_time))
    })
    .await;
    r.ok("set_rate", playback.set_rate(1.25).await);
    r.check(
        "rate",
        matches!(playback.rate().await, Ok(v) if v == 1.25),
        playback.rate().await,
    );
    r.ok("rate restored", playback.set_rate(1.0).await);
    r.ok("audio_quality", playback.audio_quality().await);
    r.ok("library status", v2.library().now_playing_status().await);
    r.ok("snapshot", playback.snapshot().await);
    r.ok("v1 now_playing", client.now_playing().await);
    if let Ok(old) = playback.shuffle().await {
        for on in [!old, old] {
            r.ok("set_shuffle", playback.set_shuffle(on).await);
            r.check(
                "shuffle",
                matches!(playback.shuffle().await, Ok(v) if v == on),
                on,
            );
        }
    }

    let lyrics = v2.lyrics();
    let words = LyricsOptions {
        words: true,
        ttml: true,
        ..Default::default()
    };
    r.ok(
        "lyrics current",
        lyrics.current(words).await.map(|l| l.lines.len()),
    );
    // Not every song has these, and Cider can take minutes to translate one
    let absent = |e: &CiderError| match e {
        CiderError::Server { status, .. } => *status == 404,
        CiderError::Http(e) => e.is_timeout(),
        e => matches!(e, CiderError::Interrupted(_)),
    };
    match lyrics.variations(&songs[1]).await {
        Ok(v) => {
            eprintln!("      {} variations", v.variations.len());
            if let Some(first) = v.variations.first() {
                let one = lyrics.variation(&songs[1], first.variation_id, words).await;
                r.ok("lyrics variation", one.map(|l| l.lines.len()));
            }
        }
        Err(e) => r.check("lyrics variations", absent(&e), &e),
    }
    if let Err(e) = lyrics.translations(&songs[1], "it").await {
        eprintln!("      translations: {e:?}");
        r.check("lyrics translations", absent(&e), &e);
    }

    let href = format!("/v1/catalog/it/songs/{}", songs[0]);
    r.ok("play_href", playback.play_href(&href).await);
    r.until("play_href plays", || playing(client, &songs[0]))
        .await;
    let url = format!("https://music.apple.com/it/song/x/{}", songs[2]);
    r.ok("play_url", playback.play_url(&url).await);
    r.until("play_url plays", || playing(client, &songs[2]))
        .await;
    r.ok(
        "play_collection",
        playback
            .play_collection("albums", &albums[0], Some(false))
            .await,
    );
    r.until("album queued", || async {
        queue_ids(client).await.len() > 1
    })
    .await;
    let bad = playback.play_item("songs", "not-a-song").await;
    eprintln!("      unknown song: {bad:?}");
    let bad = playback.play_collection("albums", "1", None).await;
    r.check("unknown album is an error", bad.is_err(), &bad);
}

async fn stress(r: &mut Report, client: &CiderClient) {
    let start = Instant::now();
    let mut tasks = tokio::task::JoinSet::new();
    for i in 0..300 {
        let client = client.clone();
        tasks.spawn(async move {
            match i % 3 {
                0 => client.v2().playback().snapshot().await.map(|_| ()),
                1 => client.now_playing().await.map(|_| ()),
                _ => client.v2().queue().list(0, 100).await.map(|_| ()),
            }
        });
        if tasks.len() >= 16 {
            let done = tasks.join_next().await.unwrap().unwrap();
            if done.is_err() {
                r.check("300 requests, 16 at a time", false, done);
            }
        }
    }
    while let Some(done) = tasks.join_next().await {
        if let Err(e) = done.unwrap() {
            r.check("300 requests, 16 at a time", false, e);
        }
    }
    r.check("300 requests finished", true, ());
    eprintln!("      in {:?}", start.elapsed());

    // Streams that come and go, next to one that stays
    let mut stays = client.v2().events().await.unwrap();
    for _ in 0..20 {
        let stream = client.v2().events().await;
        r.check("event stream opens", stream.is_ok(), stream.as_ref().err());
    }
    let volume = client.v2().audio().volume().await.unwrap();
    for v in [0.01, 0.0] {
        client.v2().audio().set_volume(v).await.unwrap();
    }
    let seen = tokio::time::timeout(Duration::from_secs(5), async {
        while let Some(event) = stays.next().await {
            if matches!(event, Ok(Event::VolumeChanged(_))) {
                return true;
            }
        }
        false
    });
    r.check(
        "the first stream still works",
        matches!(seen.await, Ok(true)),
        (),
    );
    let _ = client.v2().audio().set_volume(volume).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn battle() {
    let Ok(token) = std::env::var("CIDER_BATTLE_TOKEN") else {
        eprintln!("Skipping: CIDER_BATTLE_TOKEN not set");
        return;
    };
    let client = CiderClient::new().with_token(token);
    let v2 = client.v2();
    let before = v2.playback().snapshot().await.unwrap();
    assert_ne!(before.state, PlaybackState::Playing, "Cider is in use");
    assert!(queue_ids(&client).await.is_empty(), "the queue is in use");
    v2.audio().set_volume(0.0).await.unwrap();

    // A panic must not skip the cleanup
    let inner = client.clone();
    let run = tokio::spawn(async move {
        let mut r = Report::default();
        r.ok("client_info", inner.v2().client_info().await);
        settings(&mut r, &inner).await;
        music(&mut r, &inner).await;
        stress(&mut r, &inner).await;
        r
    })
    .await;

    let _ = v2.playback().pause().await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    let _ = v2.playback().stop().await;
    let _ = v2.queue().clear().await;
    v2.audio().set_volume(before.volume).await.unwrap();
    let after = v2.playback().snapshot().await.unwrap();
    eprintln!("before {before:?}\nafter  {after:?}");

    let report = run.expect("the battle panicked");
    eprintln!("{} passed, {} failed", report.passed, report.failed.len());
    assert!(report.failed.is_empty(), "{:#?}", report.failed);
}
