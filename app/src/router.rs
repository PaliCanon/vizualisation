//! The axum router (design v4, the server's layers): the origin guard
//! outermost, on every path; `/health` and `/healthz` behind it alone; then the password
//! gate around the pages and the files (the site's files answered first, the
//! app for every other path). The signature takes the boot
//! [`Config`], so `main` cannot forget a layer.
//!
//! The data files are served at their hashed URLs (`/data/…`,
//! [`crate::manifest`]), behind the gate like every file.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use leptos::prelude::LeptosOptions;
use leptos_axum::{LeptosRoutes, file_and_error_handler, generate_route_list};
use tower_http::services::ServeDir;

use crate::app::{App, shell};
use crate::boot::Config;
use crate::data::{Data, Served};
use crate::manifest::content_type;
use crate::{gate, origin};

/// A data file's URL names its content: it never changes, any cache may keep
/// it for good.
const IMMUTABLE: &str = "public, max-age=31536000, immutable";

/// The health probe's path, the server's own probes (rollout check, smoke
/// test) read. Kept beside [`LIVENESS_PATH`] until they move to it.
pub const HEALTH_PATH: &str = "/health";

/// The uniform liveness path of every public service: 200, the body `ok`,
/// never cached, behind the origin guard alone (answered before the password
/// gate and without rendering the app).
pub const LIVENESS_PATH: &str = "/healthz";

/// `GET /healthz`: `ok`, uncached.
async fn liveness() -> ([(axum::http::HeaderName, &'static str); 1], &'static str) {
    ([(header::CACHE_CONTROL, "no-store")], "ok")
}

/// The health probe: behind the origin guard only, so the rollout check
/// reaches it through the Worker without the dev password. Public data only:
/// the deploy's release (first line: `ok <env>`, then ` <sha>` for a branch
/// build, [`ReleaseInfo::health_line`]) and what each data file was built
/// from.
async fn health(axum::extract::State(data): axum::extract::State<Arc<Data>>) -> String {
    let mut lines = vec![crate::release::ReleaseInfo::server().health_line()];
    lines.extend(data.stamp_lines());
    lines.join("\n") + "\n"
}

/// `sitemap.xml`, as `crate::head::sitemap` writes it from the text index.
async fn sitemap(
    State(served): State<Served>,
) -> ([(axum::http::HeaderName, &'static str); 1], String) {
    (
        [(axum::http::header::CONTENT_TYPE, "application/xml")],
        crate::head::sitemap(&served.texts),
    )
}

/// `robots.txt`, as `crate::robots::robots_txt` writes it: www's rule, then the sitemap.
async fn robots_file() -> ([(axum::http::HeaderName, &'static str); 1], String) {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        crate::robots::robots_txt(),
    )
}

/// The files for crawlers, not for results: `sitemap.xml` (served by [`sitemap`]) and
/// `robots.txt` (answered by [`robots_file`]).
const CRAWLER_FILES: [&str; 2] = ["/sitemap.xml", "/robots.txt"];

/// `X-Robots-Tag: noindex` on the answers to [`CRAWLER_FILES`]: a crawler reads them, a
/// search engine does not list them.
async fn crawler_files_noindex(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let crawler_file = CRAWLER_FILES.contains(&request.uri().path());
    let mut response = next.run(request).await;
    if crawler_file {
        response.headers_mut().insert(
            header::HeaderName::from_static("x-robots-tag"),
            HeaderValue::from_static("noindex"),
        );
    }
    response
}

/// `/data/{file}`: the data file whose hashed name `file` is, as read at
/// boot; a 404 for any other name, a stale hash included.
async fn data_file(State(served): State<Served>, Path(file): Path<String>) -> Response {
    let found = served
        .manifest
        .file_at(&file)
        .and_then(|name| Some((name, served.data.raw.get(name)?)));
    let Some((name, bytes)) = found else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mut response = bytes.clone().into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(content_type(name)),
    );
    // Behind the dev password the gate replaces this with `private, no-store`
    // (`gate::guard` runs after the handler): a cache must not keep what
    // the password guards, so in dev the gate's header wins, on purpose.
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(IMMUTABLE));
    response
}

/// The service's router: the pages, the static files and the data files
/// behind the gate, the probe beside them, the origin guard around
/// everything; `Served` (the data, its manifest, the text index) in every
/// route's context (the map screen reads it, task 006).
pub fn router(options: LeptosOptions, config: Config, data: Arc<Data>) -> axum::Router {
    let served = Served::new(Arc::clone(&data));
    let routes = generate_route_list(App);
    let site_root = options.site_root.to_string();
    let app = axum::Router::new()
        .leptos_routes_with_context(
            &options,
            routes,
            {
                let served = served.clone();
                move || leptos::prelude::provide_context(served.clone())
            },
            {
                let options = options.clone();
                move || shell(options.clone())
            },
        )
        .route_layer(axum::middleware::from_fn(crate::telemetry::server::request))
        .fallback(file_and_error_handler(shell))
        .with_state(options);
    // The site's files first, the app for everything else: `/:uid` (an open
    // text) would otherwise answer `/favicon.ico` or `/lotus.png` with a page.
    let files = ServeDir::new(site_root)
        .append_index_html_on_directories(false)
        .call_fallback_on_method_not_allowed(true)
        .fallback(app);
    // The pages that moved to palicanon.app answer their 301 before any page is rendered
    // (`crate::moved`).
    let site = axum::Router::new()
        .route("/robots.txt", get(robots_file))
        .route("/sitemap.xml", get(sitemap).with_state(served.clone()))
        .route("/data/{file}", get(data_file).with_state(served))
        .merge(crate::moved::routes())
        .route_layer(axum::middleware::from_fn(crate::telemetry::server::request))
        .fallback_service(files)
        .layer(axum::middleware::from_fn_with_state(
            Arc::new(config.gate),
            gate::guard,
        ))
        .layer(axum::middleware::from_fn(crawler_files_noindex));
    axum::Router::new()
        // `/health` (the server's probes) and `/healthz` (the uniform check).
        .route(HEALTH_PATH, get(health).with_state(data))
        .route(LIVENESS_PATH, get(liveness))
        .route_layer(axum::middleware::from_fn(crate::telemetry::server::request))
        .merge(site)
        .layer(axum::middleware::from_fn_with_state(
            Arc::new(config.origin),
            origin::guard,
        ))
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, StatusCode, header};
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;
    use tower::ServiceExt as _;

    use super::*;
    use crate::gate::{Gate, Password};
    use crate::origin::{ORIGIN_HEADER, Origin, OriginSecret};

    /// The committed data, read once for every test of this module.
    fn data() -> Arc<Data> {
        static DATA: std::sync::OnceLock<Arc<Data>> = std::sync::OnceLock::new();
        Arc::clone(DATA.get_or_init(|| {
            let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../public");
            Arc::new(Data::load(&dir).expect("the committed data"))
        }))
    }

    const PASSWORD: &str = "gate_canary_router_1b7c";
    const SECRET: &str = "origin_canary_router_9a4d";

    fn dev() -> axum::Router {
        router(
            LeptosOptions::builder()
                .output_name("vizualisation")
                .build(),
            Config {
                gate: Gate::Password(Password::new(PASSWORD)),
                origin: Origin::Checked(OriginSecret::new(SECRET)),
            },
            data(),
        )
    }

    async fn status(path: &str, origin: bool, password: bool) -> (StatusCode, String) {
        let mut request = Request::get(path);
        if origin {
            request = request.header(ORIGIN_HEADER, SECRET);
        }
        if password {
            let pair = STANDARD.encode(format!("dev:{PASSWORD}"));
            request = request.header(header::AUTHORIZATION, format!("Basic {pair}"));
        }
        let response = dev()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let headers = format!("{:?}", response.headers());
        (status, headers)
    }

    #[tokio::test]
    async fn the_layers_answer_in_the_designs_order() {
        // (path, with the origin header, with the password, status)
        let cases = [
            ("/health", false, false, StatusCode::FORBIDDEN),
            ("/health", false, true, StatusCode::FORBIDDEN),
            ("/health", true, false, StatusCode::OK),
            ("/healthz", false, false, StatusCode::FORBIDDEN),
            ("/healthz", true, false, StatusCode::OK),
            ("/", false, true, StatusCode::FORBIDDEN),
            ("/", true, false, StatusCode::UNAUTHORIZED),
            (
                "/pkg/vizualisation.wasm",
                true,
                false,
                StatusCode::UNAUTHORIZED,
            ),
            ("/", true, true, StatusCode::OK),
        ];
        for (path, origin, password, expected) in cases {
            let (status, headers) = status(path, origin, password).await;
            assert_eq!(
                status, expected,
                "{path} origin={origin} password={password}"
            );
            assert!(!headers.contains(PASSWORD) && !headers.contains(SECRET));
        }
    }

    /// A site root holding one image, as `cargo leptos build` leaves the
    /// assets (`app/public/`) at the root of `target/site`.
    fn site_with_an_image() -> (std::path::PathBuf, Vec<u8>) {
        let root = std::env::temp_dir().join(format!("viz-router-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let png = b"\x89PNG\r\n\x1a\n not really an image".to_vec();
        std::fs::write(root.join("lotus.png"), &png).unwrap();
        (root, png)
    }

    #[tokio::test]
    async fn a_file_at_the_root_is_served_not_taken_for_a_text() {
        let (root, png) = site_with_an_image();
        let app = router(
            LeptosOptions::builder()
                .output_name("vizualisation")
                .site_root(root.to_string_lossy().into_owned())
                .build(),
            Config {
                gate: Gate::Off,
                origin: Origin::Open,
            },
            data(),
        );
        let response = app
            .oneshot(Request::get("/lotus.png").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "image/png");
        let body = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .unwrap();
        assert_eq!(body.as_ref(), png.as_slice());
    }

    #[tokio::test]
    async fn the_sitemap_is_served_as_xml_behind_the_gate() {
        let (code, headers) = status("/sitemap.xml", true, true).await;
        assert_eq!(code, StatusCode::OK);
        assert!(headers.contains("application/xml"), "{headers}");
        let (code, _) = status("/sitemap.xml", true, false).await;
        assert_eq!(code, StatusCode::UNAUTHORIZED);
    }

    /// The probe says which build answers and what each graph file was built
    /// from: `ok <sha>`, then the five stamp lines, nothing else.
    #[tokio::test]
    async fn the_probe_names_the_build_and_the_data_stamps() {
        let response = dev()
            .oneshot(
                Request::get("/health")
                    .header(ORIGIN_HEADER, SECRET)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), 1 << 16)
            .await
            .unwrap();
        let body = String::from_utf8(body.to_vec()).expect("utf-8");
        let lines: Vec<&str> = body.lines().collect();
        let stamps = data().stamp_lines();
        assert_eq!(stamps.len(), 2, "two graph files");
        assert_eq!(lines.len(), 3, "{body}");
        assert_eq!(
            lines[0],
            crate::release::ReleaseInfo::server().health_line(),
            "{body}"
        );
        assert!(lines[0].starts_with("ok "), "{body}");
        // The test process sets no `VIZ_ENV`: a local run (the env-driven
        // line is checked on the real binary, `tests/boot_process.rs`).
        assert_eq!(lines[0], "ok dev", "{body}");
        assert_eq!(&lines[1..], stamps.as_slice(), "{body}");
    }

    /// `/healthz` is the uniform liveness check of every public service: 200,
    /// the body `ok`, nothing cached, no password and no app rendered.
    #[tokio::test]
    async fn healthz_answers_ok_uncached_without_the_password() {
        let response = dev()
            .oneshot(
                Request::get("/healthz")
                    .header(ORIGIN_HEADER, SECRET)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        let body = axum::body::to_bytes(response.into_body(), 1 << 10)
            .await
            .unwrap();
        assert_eq!(body.as_ref(), b"ok");
    }

    /// `/health` stays an alias for now: the server's probes still use it.
    #[tokio::test]
    async fn health_still_answers_beside_healthz() {
        let (code, _) = status("/health", true, false).await;
        assert_eq!(code, StatusCode::OK);
    }

    /// The URL a data file of the committed data should be served at,
    /// computed here from the file's bytes, not read from the manifest.
    fn hashed(name: &str) -> (String, Vec<u8>) {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../public");
        let bytes = std::fs::read(dir.join(name)).unwrap();
        let hash = &map_formats::pairs::sha256_hex(&bytes)[..16];
        let (stem, ext) = name.rsplit_once('.').unwrap();
        (format!("/data/{stem}.{hash}.{ext}"), bytes)
    }

    /// The prod router: no gate, no origin check.
    fn prod() -> axum::Router {
        router(
            LeptosOptions::builder()
                .output_name("vizualisation")
                .build(),
            Config {
                gate: Gate::Off,
                origin: Origin::Open,
            },
            data(),
        )
    }

    async fn get_from(app: axum::Router, path: &str) -> axum::response::Response {
        app.oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn a_data_file_is_served_at_its_hashed_url_and_cached_for_good() {
        for name in crate::data::FILES {
            let (url, bytes) = hashed(name);
            let response = get_from(prod(), &url).await;
            assert_eq!(response.status(), StatusCode::OK, "{url}");
            let kind = if name == "graph-sim.bin" {
                "application/octet-stream"
            } else {
                "application/json"
            };
            assert_eq!(response.headers()[header::CONTENT_TYPE], kind, "{url}");
            assert_eq!(
                response.headers()[header::CACHE_CONTROL],
                "public, max-age=31536000, immutable",
                "{url}"
            );
            let body = axum::body::to_bytes(response.into_body(), 1 << 24)
                .await
                .unwrap();
            assert!(
                body.as_ref() == bytes.as_slice(),
                "{url}: the bytes as committed"
            );
        }
    }

    #[tokio::test]
    async fn an_unknown_or_stale_hash_is_a_404() {
        let (url, _) = hashed("graph.json");
        let (sim, _) = hashed("graph-sim.bin");
        let hash = url
            .trim_start_matches("/data/graph.")
            .trim_end_matches(".json");
        assert_eq!(
            get_from(prod(), &url).await.status(),
            StatusCode::OK,
            "{url}"
        );
        let cases = [
            "/data/graph.json".to_owned(),
            "/data/graph.0000000000000000.json".to_owned(),
            format!("/data/graph.{}.json", &hash[..15]),
            format!("/data/graph.{}.json", hash.to_uppercase()),
            format!("/data/graph.{hash}.bin"),
            format!("/data/nope.{hash}.json"),
            format!("{url}.gz"),
            sim.replace("graph-sim.", "graph."),
            format!("/data/x/{}", url.trim_start_matches("/data/")),
        ];
        for path in cases {
            assert_eq!(
                get_from(prod(), &path).await.status(),
                StatusCode::NOT_FOUND,
                "{path}"
            );
        }
    }

    #[tokio::test]
    async fn the_data_routes_are_behind_the_gate() {
        let (url, _) = hashed("graph-sim.bin");
        let (code, _) = status(&url, false, true).await;
        assert_eq!(code, StatusCode::FORBIDDEN, "no origin header");
        let (code, _) = status(&url, true, false).await;
        assert_eq!(code, StatusCode::UNAUTHORIZED, "no password");
        let (code, headers) = status(&url, true, true).await;
        assert_eq!(code, StatusCode::OK, "{headers}");
        // Behind the password the gate's header wins over the immutable one.
        assert!(headers.contains("private, no-store"), "{headers}");
        assert!(!headers.contains("immutable"), "{headers}");
    }

    /// Every data file behind the dev password has one `Cache-Control`, the
    /// gate's `private, no-store`, never `immutable`; with the gate off (prod)
    /// its one header is `IMMUTABLE`.
    #[tokio::test]
    async fn a_data_file_is_private_behind_the_gate_and_immutable_without() {
        let pair = STANDARD.encode(format!("dev:{PASSWORD}"));
        for name in crate::data::FILES {
            let (url, _) = hashed(name);
            let request = Request::get(&url)
                .header(ORIGIN_HEADER, SECRET)
                .header(header::AUTHORIZATION, format!("Basic {pair}"))
                .body(Body::empty())
                .unwrap();
            let gated = dev().oneshot(request).await.unwrap();
            assert_eq!(gated.status(), StatusCode::OK, "{url}");
            let values: Vec<_> = gated
                .headers()
                .get_all(header::CACHE_CONTROL)
                .iter()
                .collect();
            assert_eq!(values, ["private, no-store"], "{url}");
            let open = get_from(prod(), &url).await;
            let values: Vec<_> = open
                .headers()
                .get_all(header::CACHE_CONTROL)
                .iter()
                .collect();
            assert_eq!(values, [IMMUTABLE], "{url}");
        }
    }

    #[tokio::test]
    async fn a_page_behind_the_password_is_not_cached() {
        let (_, headers) = status("/", true, true).await;
        assert!(headers.contains("private, no-store"), "{headers}");
    }

    /// A text's address whose uid no view has is a 404, behind and in
    /// front of a view, with the not-found page, not indexed; a uid one view
    /// has is a page (200), whichever view the address names. The test views
    /// removed in 011 (PCA, UMAP, t-SNE) are no view: their addresses are 404s.
    #[tokio::test]
    async fn a_uid_in_no_view_is_a_404() {
        for path in [
            "/zz999",
            "/sim/zz999",
            "/tsne/mn99999",
            "/pca",
            "/umap",
            "/tsne",
            "/pca/mn10",
            "/umap/ds1.1",
            "/tsne/mn10",
        ] {
            let response = get_from(prod(), path).await;
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
            let body = axum::body::to_bytes(response.into_body(), 1 << 24)
                .await
                .unwrap();
            let body = String::from_utf8(body.to_vec()).unwrap();
            assert!(
                body.contains(r#"<meta name="robots" content="noindex">"#),
                "{path}: {body}"
            );
        }
        for path in ["/mn10", "/sim/mn10", "/ds1.1", "/sim/ds1.1"] {
            let response = get_from(prod(), path).await;
            assert_eq!(response.status(), StatusCode::OK, "{path}");
        }
    }

    /// A trailing slash past a text or a view is a 404 with the not-found page, not indexed,
    /// no panel: what main's SSR answered before the fragment (read on main at 75f3173:
    /// `/mn10/`, `/sim/mn10/` and `/sim/` 404, `/mn10` and `/sim/mn10` 200; 012 review
    /// #10554).
    #[tokio::test]
    async fn a_trailing_slash_is_a_404_as_before_the_fragment() {
        for path in ["/sim/mn10/", "/mn10/", "/sim/"] {
            let response = get_from(prod(), path).await;
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
            let body = axum::body::to_bytes(response.into_body(), 1 << 24)
                .await
                .unwrap();
            let body = String::from_utf8(body.to_vec()).unwrap();
            assert!(
                body.contains(r#"<meta name="robots" content="noindex">"#),
                "{path}: {body}"
            );
            assert!(!body.contains("Read on SuttaCentral"), "{path}: {body}");
        }
    }

    /// The 404 is search's page in each language (task 030): the status 404, the lotus and
    /// the brand "PaliCanon" (the site's word on every site, not the catalogue's "Suttas
    /// Map"), the eyebrow, the title "Anattā", the body and the link home, word for word.
    #[tokio::test]
    async fn the_404_reads_as_searchs_in_each_language() {
        for (cookie, body_text, home) in [
            (
                "pc_lang=en",
                "You looked for a page here and found no self in it. Like every conditioned thing, this address arose, and has already passed.",
                "Return to the map",
            ),
            (
                "pc_lang=fr",
                "Vous cherchiez une page ici et n’y avez trouvé aucun soi. Comme toute chose conditionnée, cette adresse est apparue, et a déjà disparu.",
                "Revenir à la carte",
            ),
            (
                "pc_lang=vi",
                "Bạn tìm một trang ở đây và không thấy có tự ngã nào trong đó. Như mọi pháp hữu vi, địa chỉ này đã sinh khởi, và đã diệt đi rồi.",
                "Trở về bản đồ",
            ),
        ] {
            let (status, _, html) =
                call(prod(), "GET", "/no-such-page/x/y", &[("Cookie", cookie)]).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{cookie}");
            let start = html
                .find(r#"class="mx-auto flex min-h-dvh max-w-[64rem]"#)
                .unwrap_or_else(|| panic!("{cookie}: no 404 column: {html}"));
            let column = &html[start..];
            let column = &column[..column.find("</div>").unwrap()];
            assert!(column.contains("PaliCanon</a>"), "{cookie}: {column}");
            assert!(!column.contains("Suttas Map"), "{cookie}: {column}");
            assert!(column.contains(">404</p>"), "{cookie}: {column}");
            assert!(column.contains(">Anattā</h1>"), "{cookie}: {column}");
            assert!(
                column.contains(&format!(">{body_text}</p>")),
                "{cookie}: {column}"
            );
            assert!(
                column.contains(&format!(">{home}</a>")),
                "{cookie}: {column}"
            );
        }
    }

    /// The sitemap lists the texts too: one `<loc>` per listed text, at its
    /// canonical address, after the home and the pages.
    #[tokio::test]
    async fn the_sitemap_names_the_texts() {
        let response = get_from(prod(), "/sitemap.xml").await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), 1 << 24)
            .await
            .unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(
            body.contains("<loc>https://map.palicanon.app/mn10</loc>"),
            "{body}"
        );
        assert_eq!(
            body.matches("<loc>").count(),
            1 + 7308,
            "the home and the listed texts"
        );
        assert!(
            !body.contains("<loc>https://map.palicanon.app/an1.17</loc>"),
            "{body}"
        );
        assert!(
            body.contains("<loc>https://map.palicanon.app/sim/ds1.1</loc>"),
            "{body}"
        );
        for page in ["acknowledgements", "terms", "privacy", "legal", "support"] {
            assert!(
                !body.contains(&format!("<loc>https://map.palicanon.app/{page}</loc>")),
                "{page} lives on palicanon.app: {body}"
            );
        }
    }

    /// A text left out of the sitemap is still a page: 200, indexable (no `noindex`, no robots meta).
    #[tokio::test]
    async fn a_text_left_out_of_the_sitemap_is_still_served() {
        let (status, headers, body) = call(prod(), "GET", "/an1.17", &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert!(headers.get("x-robots-tag").is_none(), "{headers:?}");
        assert!(!body.contains("noindex"), "{body}");
        assert!(!body.contains(r#"<meta name="robots""#), "{body}");
    }

    /// A language's code, its prefix on palicanon.app, and the requests' headers that pick it.
    type LanguageCases = (
        &'static str,
        &'static str,
        Vec<Vec<(&'static str, &'static str)>>,
    );

    /// The five pages that moved to palicanon.app.
    const MOVED: [&str; 5] = ["acknowledgements", "terms", "privacy", "legal", "support"];

    /// `method path` on `app` with `headers`: the status, the headers, the body.
    async fn call(
        app: axum::Router,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
    ) -> (StatusCode, axum::http::HeaderMap, String) {
        let mut request = Request::builder().method(method).uri(path);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let response = app
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let body = axum::body::to_bytes(response.into_body(), 1 << 24)
            .await
            .unwrap();
        (status, headers, String::from_utf8(body.to_vec()).unwrap())
    }

    /// 5 pages x 3 languages (cookie, `Accept-Language` or nothing) x slash / no slash x
    /// GET / HEAD: a 301 to the page on palicanon.app (English bare, fr and vi under their
    /// prefix, the slash form), no body, a verdict that depends on the request's language
    /// and so is never cached for good (search-front 037).
    #[tokio::test]
    async fn the_moved_pages_are_a_301_to_palicanon_app_in_the_language() {
        let languages: [LanguageCases; 3] = [
            (
                "en",
                "",
                vec![
                    vec![],
                    vec![("Accept-Language", "en-GB,en;q=0.9")],
                    vec![("Accept-Language", "de-DE,de;q=0.9")],
                    vec![("Cookie", "pc_lang=en")],
                ],
            ),
            (
                "fr",
                "/fr",
                vec![
                    vec![("Cookie", "a=b; pc_lang=fr; c=d")],
                    vec![("Accept-Language", "fr-FR,fr;q=0.9,en;q=0.5")],
                ],
            ),
            (
                "vi",
                "/vi",
                vec![
                    vec![("Cookie", "pc_lang=vi")],
                    vec![("Accept-Language", "vi-VN,vi;q=0.9")],
                ],
            ),
        ];
        for (lang, prefix, requests) in languages {
            for headers in requests {
                for page in MOVED {
                    for path in [format!("/{page}"), format!("/{page}/")] {
                        for method in ["GET", "HEAD"] {
                            let case = format!("{method} {path} {lang} {headers:?}");
                            let (status, got, body) = call(prod(), method, &path, &headers).await;
                            let want = format!("https://palicanon.app{prefix}/{page}/");
                            assert_eq!(status, StatusCode::MOVED_PERMANENTLY, "{case}");
                            assert_eq!(got[header::LOCATION], want.as_str(), "{case}");
                            assert_eq!(got[header::CACHE_CONTROL], "no-cache", "{case}");
                            assert_eq!(got[header::VARY], "Cookie, Accept-Language", "{case}");
                            assert_eq!(body, "", "{case}: no body");
                        }
                    }
                }
            }
        }
    }

    /// The cookie decides over `Accept-Language`, as on every page of the site; the query
    /// string is not carried to palicanon.app.
    #[tokio::test]
    async fn the_cookie_wins_over_accept_language_and_the_query_is_dropped() {
        let both = [("Cookie", "pc_lang=vi"), ("Accept-Language", "fr")];
        let (_, headers, _) = call(prod(), "GET", "/terms", &both).await;
        assert_eq!(headers[header::LOCATION], "https://palicanon.app/vi/terms/");
        let (status, headers, _) = call(prod(), "GET", "/support/?utm_source=x", &[]).await;
        assert_eq!(status, StatusCode::MOVED_PERMANENTLY);
        assert_eq!(headers[header::LOCATION], "https://palicanon.app/support/");
    }

    /// Only the five paths move: a longer path, a near miss or a capital is a 404, no
    /// redirect.
    #[tokio::test]
    async fn other_paths_are_not_moved() {
        for path in [
            "/privacyx",
            "/xprivacy",
            "/privacy/x",
            "/terms//",
            "/Privacy",
            "/fr/privacy",
        ] {
            let (status, headers, _) = call(prod(), "GET", path, &[]).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
            assert!(headers.get(header::LOCATION).is_none(), "{path}");
        }
    }

    /// An empty site root: `robots.txt` and `sitemap.xml` are answered in code.
    fn empty_site() -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("viz-empty-site-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    /// `/sitemap.xml` and `/robots.txt` are for crawlers, not results: each carries
    /// `X-Robots-Tag: noindex`; a page and an image do not.
    #[tokio::test]
    async fn the_sitemap_and_robots_txt_are_noindex() {
        let root = empty_site();
        let app = || {
            router(
                LeptosOptions::builder()
                    .output_name("vizualisation")
                    .site_root(root.to_string_lossy().into_owned())
                    .build(),
                Config {
                    gate: Gate::Off,
                    origin: Origin::Open,
                },
                data(),
            )
        };
        for path in ["/sitemap.xml", "/robots.txt"] {
            let (status, headers, body) = call(app(), "GET", path, &[]).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            assert!(!body.is_empty(), "{path}");
            let values: Vec<_> = headers.get_all("x-robots-tag").iter().collect();
            assert_eq!(values, ["noindex"], "{path}");
        }
        for path in ["/", "/mn10"] {
            let (status, headers, _) = call(app(), "GET", path, &[]).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            assert!(headers.get("x-robots-tag").is_none(), "{path}");
        }
    }

    /// `/robots.txt` is answered in code: www's rule, as text.
    #[tokio::test]
    async fn robots_txt_is_answered_in_code() {
        let root = empty_site();
        let app = router(
            LeptosOptions::builder()
                .output_name("vizualisation")
                .site_root(root.to_string_lossy().into_owned())
                .build(),
            Config {
                gate: Gate::Off,
                origin: Origin::Open,
            },
            data(),
        );
        let (status, headers, body) = call(app, "GET", "/robots.txt", &[]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CONTENT_TYPE], "text/plain; charset=utf-8");
        assert_eq!(body, crate::robots::robots_txt());
    }
}
