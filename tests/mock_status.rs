mod common;

use cider_api::CiderError;
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

// ── is_active ──

#[tokio::test]
async fn is_active_ok_on_200() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/active"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;
    client.is_active().await.unwrap();
}

#[tokio::test]
async fn is_active_ok_on_204() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/active"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    client.is_active().await.unwrap();
}

#[tokio::test]
async fn is_active_unauthorized_on_401() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/active"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    let err = client.is_active().await.unwrap_err();
    assert!(matches!(err, cider_api::CiderError::Unauthorized));
}

#[tokio::test]
async fn is_active_unauthorized_on_403() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/active"))
        .respond_with(ResponseTemplate::new(403))
        .mount(&server)
        .await;
    let err = client.is_active().await.unwrap_err();
    assert!(matches!(err, cider_api::CiderError::Unauthorized));
}

#[tokio::test]
async fn is_active_api_error_on_unexpected_status() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/active"))
        .respond_with(ResponseTemplate::new(418))
        .mount(&server)
        .await;
    let err = client.is_active().await.unwrap_err();
    assert!(matches!(err, cider_api::CiderError::Api(_)));
}

// ── is_playing ──

#[tokio::test]
async fn is_playing_returns_true() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/is-playing"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(common::fixtures::is_playing_json(true))
                .insert_header("content-type", "application/json"),
        )
        .mount(&server)
        .await;
    assert!(client.is_playing().await.unwrap());
}

#[tokio::test]
async fn is_playing_returns_false() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/is-playing"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(common::fixtures::is_playing_json(false))
                .insert_header("content-type", "application/json"),
        )
        .mount(&server)
        .await;
    assert!(!client.is_playing().await.unwrap());
}

// ── now_playing ──

#[tokio::test]
async fn now_playing_returns_track() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/now-playing"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(common::fixtures::now_playing_json())
                .insert_header("content-type", "application/json"),
        )
        .mount(&server)
        .await;

    let track = client.now_playing().await.unwrap().unwrap();
    assert_eq!(track.name, "Never Be Like You");
    assert_eq!(track.artist_name, "Flume");
    assert_eq!(track.song_id(), Some("1719861213"));
    assert_eq!(track.artwork_url(300), "https://example.com/300x300bb.jpg");
}

#[tokio::test]
async fn now_playing_returns_none_on_404() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/now-playing"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    assert!(client.now_playing().await.unwrap().is_none());
}

#[tokio::test]
async fn now_playing_returns_none_on_204() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/now-playing"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    assert!(client.now_playing().await.unwrap().is_none());
}

#[tokio::test]
async fn now_playing_returns_none_on_unparseable_json() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/now-playing"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(r#"{"garbage": true}"#)
                .insert_header("content-type", "application/json"),
        )
        .mount(&server)
        .await;
    assert!(client.now_playing().await.unwrap().is_none());
}

#[tokio::test]
async fn now_playing_reports_server_errors() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/now-playing"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    assert!(client.now_playing().await.is_err());
}

#[tokio::test]
async fn status_reads_report_a_rejected_token() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(403).set_body_string(r#"{"error":"UNAUTHORIZED_APP_TOKEN"}"#),
        )
        .mount(&server)
        .await;
    use cider_api::CiderError::Unauthorized;
    assert!(matches!(client.now_playing().await, Err(Unauthorized)));
    assert!(matches!(client.is_playing().await, Err(Unauthorized)));
    assert!(matches!(client.get_queue().await, Err(Unauthorized)));
}

// Verbatim answer of Cider 4.1.0 with nothing loaded.
#[tokio::test]
async fn now_playing_is_none_for_a_stub_without_track() {
    let (server, client) = common::setup().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/playback/now-playing"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"status":"ok","info":{"inFavorites":false,"inLibrary":false,"shuffleMode":0,"repeatMode":0,"flavor":"256","bpm":null,"key":null}}"#,
        ))
        .mount(&server)
        .await;
    assert!(client.now_playing().await.unwrap().is_none());
}

#[tokio::test]
async fn redirects_are_errors_and_never_leak_the_token() {
    let (elsewhere, _) = common::setup().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(ResponseTemplate::new(200).set_body_string("{}"))
        .expect(0)
        .mount(&elsewhere)
        .await;
    let (server, client) = common::setup().await;
    let client = client.with_token("secret");
    Mock::given(wiremock::matchers::any())
        .respond_with(ResponseTemplate::new(307).insert_header("location", elsewhere.uri()))
        .mount(&server)
        .await;
    assert!(client.play().await.is_err());
    assert!(client.now_playing().await.is_err());
    assert!(client.v2().playback().play().await.is_err());
}

#[tokio::test]
async fn every_v1_call_recognises_a_rejected_token() {
    let (server, client) = common::setup().await;
    Mock::given(wiremock::matchers::any())
        // A body that would parse, to prove the status is looked at
        .respond_with(ResponseTemplate::new(403).set_body_string(r#"{"volume":1,"value":1}"#))
        .mount(&server)
        .await;
    let unauthorized = |e: Option<CiderError>| matches!(e, Some(CiderError::Unauthorized));
    assert!(unauthorized(client.get_volume().await.err()));
    assert!(unauthorized(client.get_repeat_mode().await.err()));
    assert!(unauthorized(client.get_shuffle_mode().await.err()));
    assert!(unauthorized(client.get_autoplay().await.err()));
    assert!(unauthorized(client.play().await.err()));
    assert!(unauthorized(client.seek(1.0).await.err()));
    assert!(unauthorized(client.set_volume(1.0).await.err()));
}

#[tokio::test]
async fn odd_metadata_does_not_hide_the_track() {
    let (server, client) = common::setup().await;
    let track = r#"{"name":"Song","artistName":null,"artwork":null,"genreNames":null,
        "durationInMillis":234000.0,"trackNumber":null,"hasLyrics":null,
        "playParams":{"id":123,"kind":"song","catalogId":456}}"#;
    Mock::given(path("/api/v1/playback/now-playing"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(format!(r#"{{"status":"ok","info":{track}}}"#)),
        )
        .mount(&server)
        .await;
    Mock::given(path("/api/v2/playback/now-playing"))
        .respond_with(ResponseTemplate::new(200).set_body_string(format!(r#"{{"data":{track}}}"#)))
        .mount(&server)
        .await;
    let v1 = client.now_playing().await.unwrap().unwrap();
    let v2 = client.v2().playback().now_playing().await.unwrap().unwrap();
    for track in [v1, v2] {
        assert_eq!(track.duration_in_millis, 234_000);
        assert_eq!(track.song_id(), Some("123"));
        assert_eq!(track.play_params.unwrap().shareable_id(), Some("456"));
    }
}

#[tokio::test]
async fn raw_catalog_paths_cannot_reach_other_endpoints() {
    let (server, client) = common::setup().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"data":{}}"#))
        .expect(1)
        .mount(&server)
        .await;
    let v2 = client.v2();
    for path in [
        "../../client/tokens",
        "v1/%2e%2e/../../client/tokens",
        "v1/.\t./../../config",
    ] {
        let result = v2.catalog().raw(path).await;
        assert!(
            matches!(&result, Err(e) if e.code() == Some("INVALID_REQUEST")),
            "{path}: {result:?}"
        );
    }
    v2.catalog().raw("v1/me/storefront?x=../..").await.unwrap();
}
