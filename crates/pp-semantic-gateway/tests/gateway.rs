//! The gateway as a browser sees it: the sign-in, the session, the two
//! services over JSON, the pages, the log and the metrics.

use std::time::Duration;

use pp_semantic_gateway::session::{Key, Session, SESSION_COOKIE};
use serde_json::{json, Value};

mod support;
use support::{
    arguments, now, nowhere, sign_in, url_query, Browser, Gateway, Provider, Scratch, Services,
    StandIn, Ticket, CLIENT_ID, LINE, SESSION_KEY, VERSION,
};

const PAID_BY_LINE: &str = r#"{"metric":"paid_losses","dimensions":["loss_line"]}"#;

fn release_path(rest: &str) -> String {
    format!("/api/v1/lines/{LINE}/releases/{VERSION}/{rest}")
}

/// A gateway on plain loopback in front of the two services, with its log on.
async fn started(scratch: &Scratch, provider: &Provider, more: &[&str]) -> (Gateway, Services) {
    let services = support::services(scratch, StandIn::by_line(), None).await;
    let mut args = arguments(scratch, provider, &services);
    args.extend(more.iter().map(|s| (*s).to_owned()));
    (Gateway::start(&args), services)
}

// scenario: P2-GW-001
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_signs_in() {
    let scratch = Scratch::released();
    let provider = Provider::start();
    let (gateway, _) = started(&scratch, &provider, &[]).await;
    let browser = Browser::new(&gateway.url(None, "http"), None);

    // The login sends the browser to the provider with everything the flow needs.
    let sent = browser.get("/auth/login");
    assert_eq!(sent.status, 302, "{}", sent.body);
    let location = sent.header("location").unwrap().to_owned();
    assert!(
        location.starts_with(&format!("{}/authorize?", provider.issuer)),
        "{location}"
    );
    let query = url_query(&location);
    assert_eq!(query["response_type"], "code");
    assert_eq!(query["client_id"], CLIENT_ID);
    assert_eq!(query["redirect_uri"], "http://localhost/auth/callback");
    assert_eq!(query["code_challenge_method"], "S256");
    assert!(query["scope"].split(' ').any(|s| s == "openid"));
    assert!(query["state"].len() >= 32 && query["nonce"].len() >= 32);
    assert!(query["code_challenge"].len() == 43);
    assert!(browser.cookie("__Host-ppcube-login").is_some());
    assert_eq!(sent.header("cache-control"), Some("no-store"));

    // The callback with the code and the state: a session, and the browser is sent home.
    provider.ticket(
        "code-1",
        Ticket {
            challenge: query["code_challenge"].clone(),
            claims: provider.claims(&query["nonce"]),
            other_key: false,
        },
    );
    let back = browser.get(&format!(
        "/auth/callback?code=code-1&state={}",
        query["state"]
    ));
    assert_eq!(back.status, 302, "{}", back.body);
    assert_eq!(back.header("location"), Some("/"));
    let cookie = back
        .headers_named("set-cookie")
        .into_iter()
        .find(|c| c.starts_with(&format!("{SESSION_COOKIE}=")))
        .expect("the session cookie is written")
        .to_owned();
    for attribute in ["; Path=/", "; Secure", "; HttpOnly", "; SameSite=Lax"] {
        assert!(cookie.contains(attribute), "{cookie}");
    }
    assert!(cookie.starts_with("__Host-"));
    assert!(
        browser.cookie("__Host-ppcube-login").is_none(),
        "the login cookie is cleared"
    );
    // The exchange carried the verifier whose challenge was sent, and the code.
    let exchanges = provider.exchanges();
    assert_eq!(exchanges.len(), 1);
    assert_eq!(exchanges[0]["code"], "code-1");
    assert_eq!(
        support::challenge(&exchanges[0]["code_verifier"]),
        query["code_challenge"]
    );
    assert_eq!(exchanges[0]["grant_type"], "authorization_code");
    let me = browser.get("/api/v1/session").json();
    assert_eq!(me["subject"], "person-1");

    // Every check that fails writes no session.
    let fresh = |claims: fn(&Provider, &str) -> Value, other_key: bool, wrong_state: bool| {
        let browser = Browser::new(&gateway.url(None, "http"), None);
        let sent = browser.get("/auth/login");
        let query = url_query(sent.header("location").unwrap());
        let code = format!("code-{}", query["state"]);
        provider.ticket(
            &code,
            Ticket {
                challenge: query["code_challenge"].clone(),
                claims: claims(&provider, &query["nonce"]),
                other_key,
            },
        );
        let state = if wrong_state {
            "another-state".to_owned()
        } else {
            query["state"].clone()
        };
        let back = browser.get(&format!("/auth/callback?code={code}&state={state}"));
        assert_eq!(back.status, 400, "{}", back.body);
        assert!(
            !back
                .headers_named("set-cookie")
                .iter()
                .any(|c| c.starts_with(&format!("{SESSION_COOKIE}="))
                    && !c.starts_with(&format!("{SESSION_COOKIE}=;"))),
            "{:?}",
            back.headers_named("set-cookie")
        );
        assert_eq!(browser.get("/api/v1/session").status, 401);
        back.json()["error"].as_str().unwrap().to_owned()
    };
    assert!(fresh(Provider::claims, false, true).contains("state"));
    assert!(fresh(Provider::claims, true, false).contains("not signed by the provider's key"));
    assert!(fresh(
        |p, nonce| {
            let mut claims = p.claims(nonce);
            claims["aud"] = json!("another-client");
            claims
        },
        false,
        false
    )
    .contains("not for this client"));
    assert!(fresh(
        |p, nonce| {
            let mut claims = p.claims(nonce);
            claims["exp"] = json!(now() - 120);
            claims
        },
        false,
        false
    )
    .contains("expired"));
    assert!(fresh(|p, _| p.claims("another-nonce"), false, false).contains("not for this login"));
}

// scenario: P2-GW-002
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_session_is_kept_checked_and_ended() {
    let scratch = Scratch::released();
    let provider = Provider::start();
    let (gateway, _) = started(&scratch, &provider, &["--session-hours", "2"]).await;
    let browser = Browser::new(&gateway.url(None, "http"), None);

    // Without a session: 401, with nothing of the services.
    let none = browser.get("/api/v1/session");
    assert_eq!(none.status, 401);
    assert_eq!(none.body, "");
    assert_eq!(browser.get(&release_path("metrics")).status, 401);

    let back = sign_in(&browser, &provider);
    assert_eq!(back.status, 302, "{}", back.body);
    let me = browser.get("/api/v1/session");
    assert_eq!(me.status, 200);
    let me = me.json();
    assert_eq!(me["subject"], "person-1");
    assert_eq!(me["name"], "A Person");
    assert_eq!(me["issuer"], provider.issuer);
    let issued = me["issued_at"].as_str().unwrap();
    let ends = me["ends_at"].as_str().unwrap();
    assert!(issued.ends_with('Z') && ends.ends_with('Z') && issued < ends);
    assert_eq!(me.as_object().unwrap().len(), 5);

    // A changed cookie, another key's, and one that has ended.
    let good = browser.cookie(SESSION_COOKIE).unwrap();
    let mut changed = good.clone();
    let last = changed.pop().unwrap();
    changed.push(if last == 'A' { 'B' } else { 'A' });
    browser.set_cookie(SESSION_COOKIE, &changed);
    assert_eq!(browser.get("/api/v1/session").status, 401);
    let other = Key::from_text("another-key-of-thirty-two-characters-at-least").unwrap();
    let session = Session {
        sub: "person-1".to_owned(),
        name: "A Person".to_owned(),
        iss: provider.issuer.clone(),
        iat: now(),
        exp: now() + 3600,
    };
    browser.set_cookie(SESSION_COOKIE, &other.seal(SESSION_COOKIE, &session));
    assert_eq!(browser.get("/api/v1/session").status, 401);
    let key = Key::from_text(SESSION_KEY).unwrap();
    let ended = Session {
        exp: now() - 1,
        ..session.clone()
    };
    browser.set_cookie(SESSION_COOKIE, &key.seal(SESSION_COOKIE, &ended));
    assert_eq!(browser.get("/api/v1/session").status, 401);
    browser.set_cookie(SESSION_COOKIE, &key.seal(SESSION_COOKIE, &session));
    assert_eq!(browser.get("/api/v1/session").status, 200);

    // A request that is not a GET needs the header.
    let refused = browser.post(&release_path("query/check"), PAID_BY_LINE, false);
    assert_eq!(refused.status, 403);
    assert!(refused.json()["error"]
        .as_str()
        .unwrap()
        .contains("X-Ppcube-Request"));
    let checked = browser.post(&release_path("query/check"), PAID_BY_LINE, true);
    assert_eq!(checked.status, 200, "{}", checked.body);
    // No CORS header on anything.
    for reply in [
        &refused,
        &checked,
        &browser.get("/api/v1/session"),
        &browser.get("/"),
    ] {
        assert!(reply.header("access-control-allow-origin").is_none());
    }

    // Signing out clears the cookie.
    let out = browser.post("/auth/logout", "", true);
    assert_eq!(out.status, 204);
    let cleared = out.headers_named("set-cookie");
    assert!(
        cleared
            .iter()
            .any(|c| c.starts_with(&format!("{SESSION_COOKIE}=;")) && c.contains("Max-Age=0")),
        "{cleared:?}"
    );
    assert!(browser.cookie(SESSION_COOKIE).is_none());
    assert_eq!(browser.get("/api/v1/session").status, 401);
}

// scenario: P2-GW-003
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_pages_of_the_catalog_read_through_the_gateway() {
    let scratch = Scratch::released();
    let provider = Provider::start();
    let (gateway, _) = started(&scratch, &provider, &[]).await;
    let browser = Browser::new(&gateway.url(None, "http"), None);
    sign_in(&browser, &provider);

    let releases = browser.get(&format!("/api/v1/lines/{LINE}/releases"));
    assert_eq!(releases.status, 200, "{}", releases.body);
    assert_eq!(releases.header("cache-control"), Some("no-store"));
    assert_eq!(releases.header("content-type"), Some("application/json"));
    let releases = releases.json();
    assert_eq!(releases["releases"][0]["version"], VERSION);
    assert_eq!(releases["releases"][0]["checks"], Value::Null);
    let counts = releases["releases"][0]["assets"].as_array().unwrap();
    assert!(
        counts
            .iter()
            .any(|c| c["kind"] == "dataset" && c["count"] == 4),
        "{counts:?}"
    );
    assert!(counts
        .iter()
        .any(|c| c["kind"] == "business-metric" && c["count"] == 10));

    let objects = browser.get(&release_path("objects")).json();
    assert_eq!(objects["objects"].as_array().unwrap().len(), 29);
    let datasets = browser.get(&release_path("objects?kind=dataset")).json();
    let datasets = datasets["objects"].as_array().unwrap();
    assert_eq!(datasets.len(), 4);
    assert!(datasets.iter().all(|o| o["kind"] == "dataset"));
    assert_eq!(datasets[0]["generated"]["kind"], "cube");

    let dataset = browser.get(&release_path("objects/dataset/claim_rows"));
    assert_eq!(dataset.status, 200, "{}", dataset.body);
    let dataset = dataset.json();
    assert_eq!(dataset["summary"]["id"], "claim_rows");
    assert_eq!(dataset["summary"]["kind"], "dataset");
    assert!(
        dataset["definition"].is_object(),
        "{}",
        dataset["definition"]
    );
    assert_eq!(dataset["definition"]["id"], "claim_rows");
    assert!(dataset["facts"].is_object());
    assert!(dataset["definition_text"]
        .as_str()
        .unwrap()
        .contains("claim_rows"));
    assert_eq!(dataset["checks"], Value::Null);

    let model = browser.get(&release_path("model")).json();
    let files = model["files"].as_array().unwrap();
    assert!(files.len() >= 5);
    assert!(files.iter().all(|f| f["text"].is_null()));
    let name = files
        .iter()
        .find(|f| f["kind"] == "cube")
        .map(|f| f["name"].as_str().unwrap().to_owned())
        .unwrap();
    let one = browser
        .get(&release_path(&format!("model?name={name}")))
        .json();
    assert_eq!(one["files"].as_array().unwrap().len(), 1);
    assert!(one["files"][0]["text"].as_str().unwrap().contains("cubes"));

    let lineage = browser.get(&release_path("lineage")).json();
    assert!(lineage["nodes"].as_array().unwrap().len() > 29);
    assert_eq!(lineage["focus"], Value::Null);
    let how: Vec<&str> = lineage["references"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["how"].as_str().unwrap())
        .collect();
    assert!(
        how.contains(&"reads-table") && how.contains(&"implements"),
        "{how:?}"
    );
    let focused = browser
        .get(&release_path("lineage?kind=view&id=paid_claims"))
        .json();
    assert!(focused["focus"].is_object());
    assert!(!focused["focus"]["dependents"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(focused["focus"]["depends_on"]
        .as_array()
        .unwrap()
        .iter()
        .any(|n| n["kind"] == "table"));
}

// scenario: P2-GW-004
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_metric_is_read_checked_and_computed() {
    let scratch = Scratch::released();
    let provider = Provider::start();
    let (gateway, _) = started(&scratch, &provider, &[]).await;
    let browser = Browser::new(&gateway.url(None, "http"), None);
    sign_in(&browser, &provider);

    let metrics = browser.get(&release_path("metrics"));
    assert_eq!(metrics.status, 200, "{}", metrics.body);
    let metrics = metrics.json();
    let listed = metrics["metrics"].as_array().unwrap();
    assert_eq!(listed.len(), 10);
    let paid = listed.iter().find(|m| m["id"] == "paid_losses").unwrap();
    assert_eq!(paid["implementations"][0], "m_paid");

    let metric = browser.get(&release_path("metrics/paid_losses")).json();
    assert_eq!(metric["id"], "paid_losses");
    assert!(metric["implementations"].is_array() || metric["implementations"].is_object());

    let checked = browser.post(&release_path("query/check"), PAID_BY_LINE, true);
    assert_eq!(checked.status, 200, "{}", checked.body);
    let plan = checked.json();
    assert_eq!(
        plan["implementation"]["technical_metric"], "m_paid",
        "{plan}"
    );
    assert_eq!(plan["considered"][0]["outcome"], "chosen");
    assert!(plan["query"].is_object());

    let computed = browser.post(&release_path("query/compute"), PAID_BY_LINE, true);
    assert_eq!(computed.status, 200, "{}", computed.body);
    let answer = computed.json();
    assert_eq!(
        answer["columns"],
        json!([
            {"id": "loss_line", "kind": "dimension"},
            {"id": "paid_losses", "kind": "metric"}
        ])
    );
    assert_eq!(
        answer["rows"],
        json!([["LIABILITY", 3400.0], ["MOTOR", 5450.0], [null, null]])
    );
    assert_eq!(answer["basis"]["metric"]["id"], "paid_losses");
    assert!(answer["basis"]["statement"].is_object());
}

// scenario: P2-GW-005
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn refused_failed_invalid_late_or_unreachable() {
    let scratch = Scratch::released();
    let provider = Provider::start();
    let (gateway, services) = started(&scratch, &provider, &[]).await;
    let browser = Browser::new(&gateway.url(None, "http"), None);
    sign_in(&browser, &provider);

    let object = browser.get(&release_path("objects/dataset/no_such"));
    assert_eq!(object.status, 422, "{}", object.body);
    let refusal = &object.json()["refusal"];
    assert_eq!(refusal["code"], "unknown-object");
    assert_eq!(refusal["at"], "id", "{refusal}");
    assert!(refusal["message"]
        .as_str()
        .unwrap()
        .contains("no such object"));
    let metric = browser.get(&release_path("metrics/no_such"));
    assert_eq!(metric.status, 422);
    assert_eq!(metric.json()["refusal"]["code"], "unknown-metric");

    let gone = browser.get(&format!("/api/v1/lines/{LINE}/releases/v9/metrics"));
    assert_eq!(gone.status, 502, "{}", gone.body);
    assert_eq!(gone.json()["failure"]["kind"], "release");

    let scraped_before = gateway.scraped("/metrics");
    let odd = browser.get(&format!("/api/v1/lines/{LINE}/releases/v%201/metrics"));
    assert_eq!(odd.status, 400, "{}", odd.body);
    assert!(odd.json()["error"].as_str().unwrap().contains("version"));
    let kind = browser.get(&release_path("objects/views/paid_claims"));
    assert_eq!(kind.status, 400);
    assert!(kind.json()["error"].as_str().unwrap().contains("kind"));
    assert_eq!(browser.get(&release_path("objects?kind=cubes")).status, 400);
    // No service was called: the services' counts of the gateway are unchanged.
    let scraped_after = gateway.scraped("/metrics");
    let answers = |text: &str| {
        text.lines()
            .filter(|l| l.contains("outcome=\"answer\"") || l.contains("outcome=\"refusal\""))
            .count()
    };
    assert_eq!(answers(&scraped_before), answers(&scraped_after));
    assert!(
        scraped_after.contains("outcome=\"invalid\"} 3"),
        "{scraped_after}"
    );

    // Late: a metric service whose engine takes longer than the gateway waits.
    let slow = support::services(&scratch, StandIn::slow(Duration::from_secs(3)), None).await;
    let mut args = arguments(&scratch, &provider, &slow);
    args.extend(["--compute-seconds", "1"].map(str::to_owned));
    let late_gateway = Gateway::start(&args);
    let late_browser = Browser::new(&late_gateway.url(None, "http"), None);
    sign_in(&late_browser, &provider);
    let started = std::time::Instant::now();
    let late = late_browser.post(&release_path("query/compute"), PAID_BY_LINE, true);
    assert_eq!(late.status, 504, "{}", late.body);
    assert!(started.elapsed() < Duration::from_secs(3));
    assert!(late.json()["error"].as_str().unwrap().contains("time"));

    // Unreachable: a catalogue service nobody listens as.
    let unreachable = Services {
        metric: services.metric.clone(),
        catalogue: nowhere(),
    };
    let args = arguments(&scratch, &provider, &unreachable);
    let lost_gateway = Gateway::start(&args);
    let lost_browser = Browser::new(&lost_gateway.url(None, "http"), None);
    sign_in(&lost_browser, &provider);
    let lost = lost_browser.get(&format!("/api/v1/lines/{LINE}/releases"));
    assert_eq!(lost.status, 503, "{}", lost.body);
    assert!(lost.json()["error"].as_str().unwrap().contains("reached"));
    // The metric service is still answered through the same gateway.
    assert_eq!(lost_browser.get(&release_path("metrics")).status, 200);
}

// scenario: P2-GW-006
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_front_end_is_served_or_not() {
    let scratch = Scratch::released();
    let provider = Provider::start();
    scratch.write(
        "web/index.html",
        "<!doctype html><title>ppcube</title><div id=app></div>\n",
    );
    scratch.write("web/assets/app-abc123.js", "console.log('app')\n");
    scratch.write("web/favicon.svg", "<svg/>\n");
    scratch.write("secret.txt", "not under the web root\n");
    let (gateway, _) = started(&scratch, &provider, &["--web-root", &scratch.text("web")]).await;
    let browser = Browser::new(&gateway.url(None, "http"), None);

    let home = browser.get("/");
    assert_eq!(home.status, 200);
    assert!(home.body.contains("<title>ppcube</title>"));
    assert_eq!(
        home.header("content-type"),
        Some("text/html; charset=utf-8")
    );
    assert_eq!(home.header("cache-control"), Some("no-store"));
    let script = browser.get("/assets/app-abc123.js");
    assert_eq!(script.status, 200);
    assert!(script.body.starts_with("console.log"));
    assert_eq!(
        script.header("content-type"),
        Some("text/javascript; charset=utf-8")
    );
    assert!(script
        .header("cache-control")
        .unwrap()
        .contains("immutable"));
    assert_eq!(
        browser.get("/favicon.svg").header("content-type"),
        Some("image/svg+xml")
    );
    // A route of the front end is the page; the pages need no session.
    let page = browser.get("/metrics/paid_losses");
    assert_eq!(page.status, 200);
    assert!(page.body.contains("<title>ppcube</title>"));
    assert_eq!(browser.get("/assets/missing.js").status, 404);
    assert_eq!(browser.get("/../secret.txt").status, 404);
    assert_eq!(browser.get("/assets/..%2F..%2Fsecret.txt").status, 404);
    assert_eq!(browser.get("/api/v1/nothing").status, 401);
    assert_eq!(browser.get("/auth/nothing").status, 404);

    let (bare, _) = started(&scratch, &provider, &[]).await;
    let bare_browser = Browser::new(&bare.url(None, "http"), None);
    assert_eq!(bare_browser.get("/").status, 404);
    assert_eq!(bare_browser.get("/metrics/paid_losses").status, 404);
    assert_eq!(bare_browser.get("/api/v1/session").status, 401);
}

// scenario: P2-GW-007
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn logged_and_counted_and_nothing_of_a_person_in_it() {
    let scratch = Scratch::released();
    let provider = Provider::start();
    let (gateway, _) = started(&scratch, &provider, &[]).await;
    let browser = Browser::new(&gateway.url(None, "http"), None);
    sign_in(&browser, &provider);
    assert_eq!(
        browser
            .get(&release_path("objects/dataset/claim_rows"))
            .status,
        200
    );
    assert_eq!(browser.get("/api/v1/session").status, 200);
    assert_eq!(
        browser.get(&release_path("metrics/paid_losses")).status,
        200
    );

    // Login, callback, object, session, metric: five lines, all JSON.
    let lines = gateway.log(5);
    let lines: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str(line).unwrap_or_else(|_| panic!("not JSON: {line}")))
        .collect();
    assert_eq!(lines.len(), 5, "{lines:?}");
    let routes: Vec<&str> = lines.iter().map(|l| l["route"].as_str().unwrap()).collect();
    assert_eq!(
        routes,
        [
            "/auth/login",
            "/auth/callback",
            "/api/v1/lines/{line}/releases/{version}/objects/{kind}/{id}",
            "/api/v1/session",
            "/api/v1/lines/{line}/releases/{version}/metrics/{id}",
        ]
    );
    for line in &lines {
        assert_eq!(line["event"], "request");
        assert_eq!(line["method"], "GET");
        assert!(line["status"].is_u64() && line["duration_ms"].is_u64());
        let text = line.to_string();
        for secret in [
            &format!("lines/{LINE}"),
            &format!("releases/{VERSION}"),
            "claim_rows",
            "paid_losses",
            "A Person",
            "code-",
        ] {
            assert!(!text.contains(secret), "{text} holds {secret}");
        }
    }
    assert_eq!(lines[0]["subject"], Value::Null);
    for line in &lines[1..] {
        assert_eq!(line["subject"], "person-1");
    }
    assert_eq!(lines[2]["status"], 200);
    assert_eq!(lines[2]["outcome"], "answer");

    let scraped = gateway.scraped("/metrics");
    assert!(scraped.starts_with("HTTP/1.1 200 OK\r\n"));
    let body = scraped.split("\r\n\r\n").nth(1).unwrap();
    assert!(body.contains(
        "ppcube_gateway_requests_total{route=\"/api/v1/lines/{line}/releases/{version}/objects/{kind}/{id}\",outcome=\"answer\"} 1"
    ), "{body}");
    assert!(body.contains(
        "ppcube_gateway_requests_total{route=\"/auth/callback\",outcome=\"redirect\"} 1"
    ));
    assert!(body.contains("ppcube_gateway_sessions_started_total 1"));
    assert!(body.contains(&format!(
        "ppcube_gateway_build_info{{version=\"{}\"}} 1",
        env!("CARGO_PKG_VERSION")
    )));
    for secret in [
        "person-1",
        "A Person",
        LINE,
        "claim_rows",
        "paid_losses",
        "v1\"",
    ] {
        assert!(!body.contains(secret), "{body} holds {secret}");
    }
    assert_eq!(
        gateway.scraped("/anything").lines().next(),
        Some("HTTP/1.1 404 Not Found")
    );
}
