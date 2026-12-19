//! Read-only private monitoring. Access values remain in memory, not URLs/storage.
use crate::dom::*;
use serde_json::{json, Value};
use std::{cell::RefCell, cmp::Ordering, sync::LazyLock};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};
static FR: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("remote.json")).unwrap());
thread_local! {static STATE:RefCell<State>=RefCell::new(State::default());}
#[derive(Default)]
struct State {
    access: Option<Access>,
    version: u64,
    history_version: u64,
    timer: i32,
    fleet: Option<Value>,
    series: Option<Value>,
    metric_temp: bool,
    hover: Option<usize>,
    plot: Option<Plot>,
    /// History window in hours; 0 means the default 24 h.
    hours: u64,
    /// 0 recent activity, 1 machines, 2 readings.
    tab: usize,
    /// Sorted column and direction (true = descending).
    sort: Option<(usize, bool)>,
    filter: String,
    detail: bool,
    /// Rows shown; long periods hold up to 2,016 readings.
    shown: usize,
}
const PAGE: usize = 50;
#[derive(Clone)]
struct Access {
    key: bool,
    value: String,
}
#[derive(Clone)]
struct Point {
    index: usize,
    t: f64,
    value: f64,
    row: Value,
}
struct Plot {
    points: Vec<Point>,
    left: f64,
    right: f64,
    start: f64,
    end: f64,
}
enum Key {
    Num(f64),
    Text(String),
}
struct Cell {
    text: String,
    key: Key,
    class: &'static str,
    coin: Option<String>,
}
fn cell(text: String, key: Key) -> Cell {
    Cell {
        text,
        key,
        class: "",
        coin: None,
    }
}
fn with(f: impl FnOnce(&mut State)) {
    STATE.with(|s| f(&mut s.borrow_mut()));
}
fn t(value: &str) -> String {
    if !lang() {
        FR[value].as_str().unwrap_or(value).into()
    } else {
        value.into()
    }
}
fn id(value: &str) -> String {
    format!("rm-{value}")
}
fn out(target: &str, value: &str) {
    text(&id(target), value);
}
fn hide(target: &str, value: bool) {
    hidden(&id(target), value);
}
fn val(target: &str) -> String {
    value(&id(target))
}
fn translate() {
    for el in all("[data-i]") {
        el.set_text_content(Some(&t(&el.get_attribute("data-i").unwrap_or_default())));
    }
    for (selector, key, name) in [
        ("[data-i-ph]", "data-i-ph", "placeholder"),
        ("[data-i-al]", "data-i-al", "aria-label"),
    ] {
        for el in all(selector) {
            let _ = el.set_attribute(name, &t(&el.get_attribute(key).unwrap_or_default()));
        }
    }
}
/// Swap a translated label and keep it translatable on the next language change.
fn label(target: &str, key: &str) {
    attr(&id(target), "data-i", key);
    out(target, &t(key));
}
fn address(value: &str) -> Option<String> {
    let a = value.trim().split('.').next().unwrap_or_default();
    regex::Regex::new(r"^[A-Za-z0-9:_-]{4,100}$")
        .unwrap()
        .is_match(a)
        .then(|| a.into())
}
fn duration(value: &Value) -> String {
    let n = finite(value).unwrap_or(0.0);
    if n < 60.0 {
        format!("{} s", n.round())
    } else if n < 3600.0 {
        format!("{} min", (n / 60.0).round())
    } else if n < 86400.0 {
        format!("{:.1} h", n / 3600.0)
    } else {
        format!("{:.1} d", n / 86400.0)
    }
}
fn temperature(value: &Value) -> String {
    value
        .as_f64()
        .filter(|n| n.is_finite())
        .map(|n| format(n, json!({"maximumFractionDigits":1})) + " °C")
        .unwrap_or_else(|| "—".into())
}
fn iso(ms: f64) -> Value {
    json!(js_sys::Date::new(&ms.into())
        .to_iso_string()
        .as_string()
        .unwrap_or_default())
}
fn stamp(value: &Value) -> String {
    value
        .as_f64()
        .filter(|v| v.is_finite())
        .map(|v| {
            date(
                &iso(v),
                json!({"day":"2-digit","month":"short","hour":"2-digit","minute":"2-digit"}),
            )
        })
        .unwrap_or_else(|| "—".into())
}
fn clock(ms: f64) -> String {
    date(&iso(ms), json!({"hour":"2-digit","minute":"2-digit"}))
}
fn day(ms: f64) -> String {
    date(
        &iso(ms),
        json!({"year":"numeric","month":"2-digit","day":"2-digit"}),
    )
}
/// "Today at 20:00", "Yesterday at 16:00", otherwise "17 Dec at 08:00" (Paris time).
fn when(ms: f64) -> String {
    if !ms.is_finite() {
        return "—".into();
    }
    let today = now();
    if day(ms) == day(today) {
        format!("{} {}", t("Today at"), clock(ms))
    } else if day(ms) == day(today - 86_400_000.0) {
        format!("{} {}", t("Yesterday at"), clock(ms))
    } else {
        format!(
            "{} {} {}",
            date(&iso(ms), json!({"day":"numeric","month":"short"})),
            t("at"),
            clock(ms)
        )
    }
}
fn count(value: usize, one: &str, many: &str) -> String {
    t(if value == 1 { one } else { many }).replace("{n}", &value.to_string())
}
fn rows(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn coin_name(code: &str) -> String {
    match code {
        "BTC" => "Bitcoin".into(),
        "BCH" => "Bitcoin Cash".into(),
        "BSV" => "Bitcoin SV".into(),
        "LTC" => "Litecoin".into(),
        "DOGE" => "Dogecoin".into(),
        "DGB" => "DigiByte".into(),
        "XEC" => "eCash".into(),
        "" => "—".into(),
        other => other.into(),
    }
}
fn coin_mark(code: &str) -> (String, bool) {
    if code == "BTC" {
        ("₿".into(), false)
    } else {
        (
            code.chars()
                .next()
                .map(String::from)
                .unwrap_or_else(|| "·".into()),
            true,
        )
    }
}
fn coin_badge(code: &str) -> String {
    let (mark, other) = coin_mark(code);
    format!(
        "<span class=\"coin{}\" aria-hidden=\"true\">{}</span>",
        if other { " other" } else { "" },
        escape(&mark)
    )
}
fn hours(s: &State) -> u64 {
    if s.hours == 0 {
        24
    } else {
        s.hours
    }
}
/// Online miners, all miners and the online average temperature.
fn fleet_numbers(s: &State) -> (usize, usize, Option<f64>) {
    let Some(data) = &s.fleet else {
        return (0, 0, None);
    };
    let miners = rows(&data["miners"]);
    let online: Vec<_> = miners.iter().filter(|m| m["online"] == true).collect();
    let temps: Vec<f64> = online
        .iter()
        .filter_map(|m| m["temp_c"].as_f64().filter(|v| v.is_finite()))
        .collect();
    let average = (!temps.is_empty()).then(|| temps.iter().sum::<f64>() / temps.len() as f64);
    (online.len(), miners.len(), average)
}
fn miner_name(s: &State, miner: &Value) -> String {
    s.fleet
        .as_ref()
        .and_then(|f| rows(&f["miners"]).iter().find(|m| m["id"] == *miner))
        .map(|m| string(&m["name"]))
        .unwrap_or_default()
}
fn miner_coin(s: &State, miner: &Value) -> String {
    s.fleet
        .as_ref()
        .and_then(|f| rows(&f["miners"]).iter().find(|m| m["id"] == *miner))
        .map(|m| string(&m["coin"]).to_uppercase())
        .unwrap_or_default()
}
fn clear_history(s: &mut State) {
    s.series = None;
    s.hover = None;
    s.plot = None;
    hide("chart-tooltip", true);
    for key in [
        "stat-average",
        "stat-maximum",
        "stat-minimum",
        "stat-temperature",
        "stat-temperature-max",
        "stat-reports",
        "stat-restarts",
        "stat-variation",
    ] {
        out(key, "—");
    }
    out("history-range", "");
    disabled(&id("export-history"), true);
    if let Some(canvas) = get(&id("chart")).and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok()) {
        if let Some(ctx) = canvas
            .get_context("2d")
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok())
        {
            ctx.clear_rect(0.0, 0.0, canvas.width().into(), canvas.height().into());
        }
    }
}
fn show_detail(s: &State) {
    hide("history", !s.detail);
    attr(
        &id("detail-link"),
        "aria-expanded",
        if s.detail { "true" } else { "false" },
    );
    label(
        "detail-label",
        if s.detail {
            "Hide details"
        } else {
            "View details"
        },
    );
}
fn lock_state(s: &mut State) {
    if let Some(root) = get("remote") {
        class(&root, "on", false);
    }
    s.version += 1;
    s.history_version += 1;
    s.access = None;
    s.fleet = None;
    s.detail = false;
    s.filter.clear();
    s.sort = None;
    clear_history(s);
    window().clear_timeout_with_handle(s.timer);
    set_value(&id("key"), "");
    set_value(&id("search"), "");
    hide("login", false);
    for key in ["logout", "board", "manage", "empty", "commands"] {
        hide(key, true);
    }
    for key in ["miners", "history-miner", "head", "rows"] {
        html(&id(key), "");
    }
    for key in ["total", "online", "power", "temp", "coin", "active"] {
        out(key, "—");
    }
    out("online", "");
    out("updated", "");
    out("notice", "");
    show_detail(s);
    translate();
}
async fn api(path: &str, method: &str) -> Result<Value, String> {
    let mut credentials = None;
    with(|s| credentials = s.access.clone().map(|a| (s.version, a)));
    let Some((version, access)) = credentials else {
        return Err(t("Connection closed"));
    };
    let origin = query("meta[name=bdl-remote-api]")
        .and_then(|e| e.get_attribute("content"))
        .unwrap_or_else(|| current_url().origin());
    let options = web_sys::RequestInit::new();
    options.set_method(method);
    options.set_credentials(web_sys::RequestCredentials::Omit);
    options.set_redirect(web_sys::RequestRedirect::Error);
    options.set_cache(web_sys::RequestCache::NoStore);
    let signal = web_sys::AbortSignal::timeout_with_u32(15000);
    options.set_signal(Some(&signal));
    let headers = web_sys::Headers::new().map_err(|_| t("Connection closed"))?;
    let _ = headers.set(
        "Authorization",
        &format!(
            "{} {}",
            if access.key { "Bearer" } else { "Address" },
            access.value
        ),
    );
    options.set_headers(&headers);
    let response = JsFuture::from(window().fetch_with_str_and_init(&(origin + path), &options))
        .await
        .map_err(|_| t("Connection failed. Last readings may be out of date."))?
        .dyn_into::<web_sys::Response>()
        .map_err(|_| t("Connection closed"))?;
    let data = if response.status() == 204 {
        Value::Null
    } else {
        json(
            &JsFuture::from(response.json().map_err(|_| t("Connection closed"))?)
                .await
                .map_err(|_| t("Connection closed"))?,
        )
    };
    let mut current = false;
    with(|s| current = s.version == version);
    if !current {
        return Err(t("Connection closed"));
    }
    if !response.ok() {
        if matches!(response.status(), 401 | 410) {
            with(lock_state);
        }
        return Err(t(data["error"]
            .as_str()
            .unwrap_or(&format!("HTTP {}", response.status()))));
    }
    Ok(data)
}
/// Large figure, online count and the chart command follow the selected metric.
fn headline(s: &State) {
    let (online, _, average) = fleet_numbers(s);
    label(
        "rate-label",
        if s.metric_temp {
            "Average temperature"
        } else {
            "Hashrate"
        },
    );
    let total = if s.metric_temp {
        temperature(&average.map(Value::from).unwrap_or(Value::Null))
    } else {
        hash(
            s.fleet
                .as_ref()
                .map(|f| &f["hashrate"])
                .unwrap_or(&Value::Null),
        )
    };
    out("total", &total);
    if s.fleet.is_some() {
        out(
            "online",
            &if online == 0 {
                t("No miner online")
            } else {
                count(online, "{n} miner online", "{n} miners online")
            },
        );
    }
    if let Some(el) = get(&id("online")) {
        class(&el, "none", online == 0);
    }
    label(
        "metric",
        if s.metric_temp {
            "Hashrate"
        } else {
            "Temperature"
        },
    );
    attr(
        &id("metric"),
        "aria-label",
        &t(if s.metric_temp {
            "Show hashrate"
        } else {
            "Show temperature"
        }),
    );
    attr(
        &id("metric"),
        "aria-pressed",
        if s.metric_temp { "true" } else { "false" },
    );
}
fn summary(s: &State) {
    let Some(data) = &s.fleet else {
        return;
    };
    let miners = rows(&data["miners"]);
    let (online, total, average) = fleet_numbers(s);
    out("power", &hash(&data["hashrate"]));
    out(
        "temp",
        &temperature(&average.map(Value::from).unwrap_or(Value::Null)),
    );
    let mut coins: Vec<String> = miners
        .iter()
        .map(|m| string(&m["coin"]).to_uppercase())
        .filter(|c| !c.is_empty())
        .collect();
    coins.sort();
    coins.dedup();
    let (name, code) = match coins.as_slice() {
        [one] => (coin_name(one), one.clone()),
        [] => ("—".into(), String::new()),
        _ => (t("Several coins"), String::new()),
    };
    out("coin", &name);
    let (mark, other) = coin_mark(&code);
    out("coin-mark", &mark);
    if let Some(el) = get(&id("coin-mark")) {
        class(&el, "other", other);
    }
    let mut active = count(online, "{n} active machine", "{n} active machines");
    if total > online {
        active += &format!(" · {} {}", total - online, t("offline"));
    }
    out("active", &active);
    headline(s);
}
fn render(s: &mut State, data: Value) {
    if let Some(root) = get("remote") {
        class(&root, "on", true);
    }
    out(
        "updated",
        &(t("Updated") + " " + &stamp(&data["recorded_at"])),
    );
    hide("login", true);
    hide("logout", false);
    hide("commands", false);
    hide("manage", !s.access.as_ref().map(|a| a.key).unwrap_or(false));
    let miners = rows(&data["miners"]);
    hide("empty", !miners.is_empty());
    hide("board", miners.is_empty());
    let mut cards = String::new();
    let mut options = String::new();
    for miner in miners {
        let metric = |label: &str, value: String| {
            format!(
                "<div class=\"metric\"><span>{}</span><strong>{}</strong></div>",
                escape(&t(label)),
                escape(&value)
            )
        };
        let mut metrics = metric("Temperature", temperature(&miner["temp_c"]));
        metrics += &metric(
            "Accepted / rejected",
            format!(
                "{} / {}",
                string(&miner["accepted"]),
                string(&miner["rejected"])
            ),
        );
        metrics += &metric("Uptime", duration(&miner["uptime_s"]));
        metrics += &metric("Power", string(&miner["power_percent"]) + " %");
        metrics += &metric(
            "Best difficulty",
            finite(&miner["best"])
                .map(|v| format(v, json!({"maximumFractionDigits":0})))
                .unwrap_or_else(|| "—".into()),
        );
        metrics += &metric(
            "Pool",
            t(if miner["pool_connected"] == true {
                "Connected"
            } else {
                "Disconnected"
            }) + " · "
                + &string(&miner["pool"]),
        );
        cards+=&format!("<article class=\"miner{}\" data-id=\"{}\"><div class=\"heading\"><h3>{}</h3><span class=\"state\">{}</span></div><small>{}</small><div class=\"rate\">{}</div><small>{} · {}</small><div class=\"metrics\">{metrics}</div></article>",if miner["online"]==true{""}else{" offline"},escape(&string(&miner["id"])),escape(&string(&miner["name"])),escape(&t(if miner["online"]==true{"Online"}else{"Offline"})),escape(&format!("{} · {} · {}",string(&miner["board"]),string(&miner["v"]),string(&miner["coin"]))),escape(&hash(&miner["hashrate"])),escape(&t("Last report")),escape(&duration(&miner["age_s"])));
        options += &format!(
            "<option value=\"{}\">{}</option>",
            escape(&string(&miner["id"])),
            escape(&string(&miner["name"]))
        );
    }
    let chosen = val("history-miner");
    html(&id("miners"), &cards);
    html(&id("history-miner"), &options);
    disabled(&id("history-miner"), miners.len() < 2);
    if miners.iter().any(|m| m["id"] == chosen) {
        set_value(&id("history-miner"), &chosen);
    }
    s.fleet = Some(data);
    summary(s);
    render_table(s);
}
fn history_stats(s: &State) {
    let data = s.series.as_ref().unwrap_or(&Value::Null);
    let summary = &data["summary"];
    out("stat-average", &hash(&summary["average"]));
    out("stat-maximum", &hash(&summary["maximum"]));
    out(
        "stat-minimum",
        &(t("Minimum") + " · " + &hash(&summary["minimum"])),
    );
    out(
        "stat-temperature",
        &temperature(&summary["temperature_average"]),
    );
    out(
        "stat-temperature-max",
        &(t("Peak") + " · " + &temperature(&summary["temperature_maximum"])),
    );
    out("stat-reports", &number(&summary["reports"]));
    out(
        "stat-restarts",
        &(t("Observed restarts") + " · " + &number(&summary["restarts"])),
    );
    out(
        "stat-variation",
        &(t("Variation")
            + " · "
            + &summary["variation_percent"]
                .as_f64()
                .map(|v| format(v, json!({"maximumFractionDigits":1})) + " %")
                .unwrap_or_else(|| "—".into())),
    );
    out(
        "history-range",
        &if whole(&summary["reports"]) > 0 {
            stamp(&summary["first_at"]) + " → " + &stamp(&summary["last_at"])
        } else {
            t("No history yet.")
        },
    );
    let points = rows(&data["points"]);
    disabled(&id("export-history"), points.is_empty());
    disabled(
        &id("metric"),
        !s.metric_temp && !points.iter().any(|p| p["temp"].is_number()),
    );
    render_table(s);
}
fn whole(value: &Value) -> u64 {
    value.as_u64().unwrap_or(0)
}
/// The three table views, built only from the fleet and the selected miner's readings.
/// Column headings, rows and the filter choices of one table view.
type View = (
    Vec<&'static str>,
    Vec<Vec<Cell>>,
    Vec<(&'static str, &'static str)>,
);
fn table(s: &State) -> View {
    if s.tab == 1 {
        let heads = vec!["Machine", "Model", "Coin", "Pool", "Hashrate", "Status"];
        let miners = s.fleet.as_ref().map(|f| rows(&f["miners"])).unwrap_or(&[]);
        let list = miners
            .iter()
            .filter(|m| match s.filter.as_str() {
                "online" => m["online"] == true,
                "offline" => m["online"] != true,
                _ => true,
            })
            .map(|m| {
                let online = m["online"] == true;
                let coin = string(&m["coin"]).to_uppercase();
                let pool = string(&m["pool"]);
                let mut pool_cell = cell(
                    if m["pool_connected"] == true {
                        pool.clone()
                    } else {
                        format!("{pool} · {}", t("Disconnected"))
                    },
                    Key::Text(pool),
                );
                if m["pool_connected"] != true {
                    pool_cell.class = "off";
                }
                let mut rate = cell(
                    hash(&m["hashrate"]),
                    Key::Num(finite(&m["hashrate"]).unwrap_or(-1.0)),
                );
                if !online {
                    rate.class = "off";
                }
                vec![
                    cell(string(&m["name"]), Key::Text(string(&m["name"]))),
                    cell(
                        format!("{} · {}", string(&m["board"]), string(&m["v"])),
                        Key::Text(string(&m["board"])),
                    ),
                    Cell {
                        coin: Some(coin.clone()),
                        ..cell(coin.clone(), Key::Text(coin))
                    },
                    pool_cell,
                    rate,
                    cell(
                        t(if online { "Online" } else { "Offline" }),
                        Key::Num(if online { 1.0 } else { 0.0 }),
                    ),
                ]
            })
            .collect();
        return (
            heads,
            list,
            vec![("", "All"), ("online", "Online"), ("offline", "Offline")],
        );
    }
    let filters = vec![
        ("", "All"),
        ("restarts", "Observed restarts"),
        ("no-temp", "No temperature"),
    ];
    let heads = if s.tab == 0 {
        vec!["Date", "Measure", "Coin", "Machine", "Hashrate", "Reports"]
    } else {
        vec![
            "Date",
            "Temperature",
            "Coin",
            "Machine",
            "Hashrate range",
            "Peak temperature",
        ]
    };
    let Some(series) = &s.series else {
        return (heads, vec![], filters);
    };
    let name = miner_name(s, &series["miner"]);
    let coin = miner_coin(s, &series["miner"]);
    let mut previous: Option<&Value> = None;
    let mut list = Vec::new();
    for p in rows(&series["points"]) {
        let restart = p["mixed_boots"] == true
            || previous
                .map(|b| !p["boot"].is_null() && *b != p["boot"])
                .unwrap_or(false);
        previous = Some(&p["boot"]);
        let keep = match s.filter.as_str() {
            "restarts" => restart,
            "no-temp" => !p["temp"].is_number(),
            _ => true,
        };
        if !keep {
            continue;
        }
        let time = p["t"].as_f64().unwrap_or(f64::NAN);
        let samples = p.get("samples").unwrap_or(&json!(1)).clone();
        let mut row = vec![cell(when(time), Key::Num(time))];
        if s.tab == 0 {
            row.push(cell(
                t(if restart {
                    "Restart observed"
                } else {
                    "Mining reading"
                }),
                Key::Text(if restart { "1" } else { "0" }.into()),
            ));
        } else {
            row.push(cell(
                temperature(&p["temp"]),
                Key::Num(p["temp"].as_f64().unwrap_or(f64::NEG_INFINITY)),
            ));
        }
        row.push(Cell {
            coin: Some(coin.clone()),
            ..cell(coin.clone(), Key::Text(coin.clone()))
        });
        row.push(cell(name.clone(), Key::Text(name.clone())));
        if s.tab == 0 {
            row.push(cell(
                hash(&p["rate"]),
                Key::Num(finite(&p["rate"]).unwrap_or(-1.0)),
            ));
            let reports = samples.as_u64().unwrap_or(1) as usize;
            row.push(cell(
                count(reports, "{n} report", "{n} reports"),
                Key::Num(reports as f64),
            ));
        } else {
            let low = p.get("min_rate").unwrap_or(&p["rate"]);
            let high = p.get("max_rate").unwrap_or(&p["rate"]);
            row.push(cell(
                format!("{} – {}", hash(low), hash(high)),
                Key::Num(finite(high).unwrap_or(-1.0)),
            ));
            let peak = p.get("max_temp").unwrap_or(&p["temp"]);
            row.push(cell(
                temperature(peak),
                Key::Num(peak.as_f64().unwrap_or(f64::NEG_INFINITY)),
            ));
        }
        list.push(row);
    }
    list.reverse();
    (heads, list, filters)
}
fn render_table(s: &State) {
    if get(&id("rows")).is_none() {
        return;
    }
    let (heads, mut list, filters) = table(s);
    let search = val("search").trim().to_lowercase();
    if !search.is_empty() {
        list.retain(|row| row.iter().any(|c| c.text.to_lowercase().contains(&search)));
    }
    if let Some((column, descending)) = s.sort {
        list.sort_by(|a, b| {
            let order = match (&a[column].key, &b[column].key) {
                (Key::Num(x), Key::Num(y)) => x.total_cmp(y),
                (Key::Text(x), Key::Text(y)) => x.to_lowercase().cmp(&y.to_lowercase()),
                _ => Ordering::Equal,
            };
            if descending {
                order.reverse()
            } else {
                order
            }
        });
    }
    let total = list.len();
    list.truncate(s.shown.max(PAGE));
    let head = heads
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let sort = match s.sort {
                Some((c, true)) if c == i => "descending",
                Some((c, false)) if c == i => "ascending",
                _ => "none",
            };
            format!(
                "<th scope=\"col\" aria-sort=\"{sort}\"><button type=\"button\" data-sort=\"{i}\">{}</button></th>",
                escape(&t(h))
            )
        })
        .collect::<String>();
    html(&id("head"), &format!("<tr>{head}</tr>"));
    let body = list
        .iter()
        .map(|row| {
            let cells = row
                .iter()
                .map(|c| {
                    format!(
                        "<td{}>{}{}</td>",
                        if c.class.is_empty() {
                            String::new()
                        } else {
                            format!(" class=\"{}\"", c.class)
                        },
                        c.coin.as_deref().map(coin_badge).unwrap_or_default(),
                        escape(&c.text)
                    )
                })
                .collect::<String>();
            format!("<tr>{cells}</tr>")
        })
        .collect::<String>();
    html(&id("rows"), &body);
    let remaining = total.saturating_sub(list.len());
    hide("more", remaining == 0);
    out(
        "more",
        &t("Show more ({n} more)").replace("{n}", &remaining.to_string()),
    );
    let empty = if total > 0 {
        None
    } else if s.tab != 1 && s.series.is_none() {
        Some(if s.fleet.is_some() {
            "Loading readings…"
        } else {
            "No history yet."
        })
    } else if s.tab != 1
        && s.filter.is_empty()
        && search.is_empty()
        && s.series
            .as_ref()
            .map(|v| rows(&v["points"]).is_empty())
            .unwrap_or(true)
    {
        Some("No history yet.")
    } else {
        Some("No result")
    };
    hide("table-empty", empty.is_none());
    out("table-empty", &empty.map(t).unwrap_or_default());
    let options = filters
        .iter()
        .map(|(value, name)| {
            format!(
                "<label><input type=\"radio\" name=\"rm-filter\" value=\"{value}\"{}> {}</label>",
                if s.filter == *value { " checked" } else { "" },
                escape(&t(name))
            )
        })
        .collect::<String>();
    html(
        &id("filter-options"),
        &format!(
            "<legend class=\"visually-hidden\">{}</legend>{options}",
            escape(&t("Filters"))
        ),
    );
    attr(
        &id("filter"),
        "data-active",
        if s.filter.is_empty() { "false" } else { "true" },
    );
    let active = filters
        .iter()
        .find(|(value, _)| !s.filter.is_empty() && *value == s.filter)
        .map(|(_, name)| format!("{} · {}", t("Filters"), t(name)))
        .unwrap_or_else(|| t("Filters"));
    attr(&id("filter-label"), "aria-label", &active);
}
fn set_tab(s: &mut State, tab: usize) {
    s.tab = tab.min(2);
    s.shown = 0;
    s.sort = None;
    s.filter.clear();
    set_value(&id("search"), "");
    for el in all("#remote [data-tab]") {
        let selected = el.get_attribute("data-tab").as_deref() == Some(&s.tab.to_string());
        let _ = el.set_attribute("aria-selected", if selected { "true" } else { "false" });
        let _ = el.set_attribute("tabindex", if selected { "0" } else { "-1" });
    }
    attr(
        &id("table-panel"),
        "aria-labelledby",
        &id(&format!("tab-{}", s.tab)),
    );
    remove_attr(&id("filter"), "open");
    render_table(s);
}
async fn history() {
    let miner = val("history-miner");
    if miner.is_empty() {
        return;
    }
    let mut request = (0, 0, 24);
    with(|s| {
        s.history_version += 1;
        request = (s.version, s.history_version, hours(s));
        let hours = request.2;
        if s.series
            .as_ref()
            .map(|v| v["miner"] != miner || v["hours"] != hours)
            .unwrap_or(true)
        {
            clear_history(s);
            out("history-note", &t("Loading readings…"));
            hide("chart-empty", false);
            out("chart-empty", &t("Loading readings…"));
            render_table(s);
        }
    });
    let hours = request.2;
    let result = api(
        &format!(
            "/api/remote/history?miner={}&hours={hours}",
            js_sys::encode_uri_component(&miner)
        ),
        "GET",
    )
    .await;
    with(|s| {
        if (s.version, s.history_version) != (request.0, request.1) {
            return;
        }
        match result {
            Ok(mut data) => {
                data["miner"] = miner.into();
                data["hours"] = hours.into();
                s.series = Some(data);
                s.shown = 0;
                s.hover = None;
                history_stats(s);
                draw(s);
            }
            Err(error) => {
                clear_history(s);
                hide("chart-empty", false);
                out("chart-empty", &t("History unavailable"));
                out("history-note", &error);
                render_table(s);
            }
        }
    });
}
/// Hashrate axis unit chosen from the largest value, so ticks read like "6,15".
fn scale(max: f64) -> (f64, &'static str) {
    let units = ["H/s", "kH/s", "MH/s", "GH/s", "TH/s", "PH/s", "EH/s"];
    let mut divisor = 1.0;
    let mut i = 0;
    while max / divisor >= 1000.0 && i < 6 {
        divisor *= 1000.0;
        i += 1;
    }
    (divisor, units[i])
}
fn draw(s: &mut State) {
    let Some(series) = s.series.as_ref() else {
        return;
    };
    let Some(canvas) = get(&id("chart")).and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok())
    else {
        return;
    };
    let width = f64::from(canvas.client_width());
    let height = f64::from(canvas.client_height());
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let ratio = window().device_pixel_ratio().clamp(1.0, 3.0);
    canvas.set_width((width * ratio) as u32);
    canvas.set_height((height * ratio) as u32);
    let Some(ctx) = canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok())
    else {
        return;
    };
    let _ = ctx.scale(ratio, ratio);
    let rows = rows(&series["points"]);
    let points: Vec<_> = rows
        .iter()
        .enumerate()
        .filter_map(|(index, row)| {
            Some(Point {
                index,
                t: row["t"].as_f64()?,
                value: row[if s.metric_temp { "temp" } else { "rate" }]
                    .as_f64()
                    .filter(|n| n.is_finite())?,
                row: row.clone(),
            })
        })
        .collect();
    out(
        "history-note",
        &t(if rows.is_empty() {
            "No history yet."
        } else if rows.len() == 1 {
            "Only one reading in this period. Reports arrive every five minutes."
        } else {
            "Statistics use received reports. Missing periods are left empty."
        }),
    );
    hide("chart-empty", !points.is_empty());
    if points.is_empty() {
        out(
            "chart-empty",
            &t(if rows.is_empty() {
                "No history yet."
            } else {
                "No temperature readings."
            }),
        );
        hide("chart-tooltip", true);
        s.plot = None;
        return;
    }
    let end = series["window_end"].as_f64().unwrap_or_else(now);
    let window_start = series["window_start"]
        .as_f64()
        .unwrap_or(end - series["hours"].as_f64().unwrap_or(24.0) * 3600000.0);
    let start = window_start.max(
        rows.first()
            .and_then(|r| r["t"].as_f64())
            .unwrap_or(window_start),
    );
    let end = end.max(start + 1.0);
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for point in &points {
        let min = point.row[if s.metric_temp { "temp" } else { "min_rate" }]
            .as_f64()
            .unwrap_or(point.value);
        let max = point.row[if s.metric_temp {
            "max_temp"
        } else {
            "max_rate"
        }]
        .as_f64()
        .unwrap_or(point.value);
        low = low.min(min);
        high = high.max(max);
    }
    let padding = ((high - low) * 0.15).max(high.abs() * 0.035).max(0.01);
    let min = if s.metric_temp {
        low - padding
    } else {
        (low - padding).max(0.0)
    };
    let max = high + padding;
    let narrow = width < 500.0;
    let left = if narrow { 70.0 } else { 101.0 };
    let right = width - 14.0;
    let top = 12.0;
    let bottom = height - 29.0;
    let x = |time: f64| left + (right - left) * (time - start) / (end - start);
    let y = |value: f64| bottom - (bottom - top) * (value - min) / (max - min);
    let dark = document()
        .document_element()
        .and_then(|r| r.get_attribute("data-theme"))
        .as_deref()
        != Some("light");
    let foreground = if dark { "#eeeeee" } else { "#3d4450" };
    let color = if dark { "#2c80ff" } else { "#1f6fff" };
    let (divisor, unit) = scale(max);
    let axis = |value: f64| {
        if s.metric_temp {
            format(
                value,
                json!({"minimumFractionDigits":1,"maximumFractionDigits":1}),
            )
        } else {
            format(
                value / divisor,
                json!({"minimumFractionDigits":2,"maximumFractionDigits":2}),
            )
        }
    };
    ctx.set_font(&format!(
        "{}px Inter, Arial, sans-serif",
        if narrow { 12 } else { 15 }
    ));
    ctx.set_fill_style_str(foreground);
    ctx.set_text_align("right");
    for i in 0..6 {
        let value = max - (max - min) * f64::from(i) / 5.0;
        let _ = ctx.fill_text(&format!("{}  –", axis(value)), left - 24.0, y(value) + 5.0);
    }
    ctx.set_text_align("center");
    for i in 0..6 {
        if narrow && i % 2 == 1 {
            continue;
        }
        let time = start + (end - start) * f64::from(i) / 5.45;
        let px = x(time);
        ctx.fill_rect(px, bottom + 1.0, 1.0, 8.0);
        let tick = if hours(s) > 24 {
            date(&iso(time), json!({"weekday":"short","day":"numeric"}))
        } else {
            clock(time)
        };
        let _ = ctx.fill_text(&tick, px, height - 3.0);
    }
    ctx.set_text_align("left");
    ctx.set_stroke_style_str(color);
    ctx.set_fill_style_str(color);
    ctx.set_line_width(3.8);
    ctx.set_line_join("round");
    ctx.set_line_cap("round");
    let interval = series["interval_ms"].as_f64().unwrap_or(300000.0);
    let mut previous: Option<&Point> = None;
    ctx.begin_path();
    for point in &points {
        let continuous = previous
            .map(|p| {
                point.index == p.index + 1
                    && point.row["mixed_boots"] != true
                    && p.row["mixed_boots"] != true
                    && point.row["boot"] == p.row["boot"]
                    && point.t - p.t <= interval * 2.5
            })
            .unwrap_or(false);
        if continuous {
            ctx.line_to(x(point.t), y(point.value));
        } else {
            ctx.move_to(x(point.t), y(point.value));
            ctx.fill_rect(x(point.t) - 2.0, y(point.value) - 2.0, 4.0, 4.0);
        }
        previous = Some(point);
    }
    ctx.stroke();
    if let Some(last) = points.last() {
        ctx.begin_path();
        let _ = ctx.arc(x(last.t), y(last.value), 6.0, 0.0, std::f64::consts::TAU);
        ctx.fill();
    }
    let chosen = s.hover.and_then(|i| points.iter().find(|p| p.index == i));
    hide("chart-tooltip", chosen.is_none());
    if let Some(point) = chosen {
        let px = x(point.t);
        let py = y(point.value);
        ctx.set_stroke_style_str(foreground);
        ctx.set_line_width(1.0);
        ctx.set_global_alpha(0.45);
        ctx.begin_path();
        ctx.move_to(px, top);
        ctx.line_to(px, bottom);
        ctx.stroke();
        ctx.set_global_alpha(1.0);
        ctx.set_fill_style_str(color);
        ctx.begin_path();
        let _ = ctx.arc(px, py, 5.0, 0.0, std::f64::consts::TAU);
        ctx.fill();
        if let Some(tip) = get(&id("chart-tooltip")) {
            for (selector, label) in [
                ("time", stamp(&json!(point.t))),
                (
                    "strong",
                    if s.metric_temp {
                        temperature(&point.row["temp"])
                    } else {
                        hash(&point.row["rate"])
                    },
                ),
                (
                    "small",
                    number(point.row.get("samples").unwrap_or(&json!(1)))
                        + " "
                        + &t("reports")
                        + " · "
                        + &if s.metric_temp {
                            hash(&point.row["rate"])
                        } else {
                            temperature(&point.row["temp"])
                        },
                ),
            ] {
                if let Some(el) = tip.query_selector(selector).ok().flatten() {
                    el.set_text_content(Some(&label));
                }
            }
            if let Some(el) = tip.dyn_ref::<web_sys::HtmlElement>() {
                let _ = el.style().set_property(
                    "left",
                    &format!(
                        "{}px",
                        (px + 12.0)
                            .min(width - f64::from(el.offset_width()))
                            .max(0.0)
                    ),
                );
                let _ = el.style().set_property(
                    "top",
                    &format!("{}px", (py - f64::from(el.offset_height()) - 12.0).max(0.0)),
                );
            }
        }
    }
    let miner = miner_name(s, &series["miner"]);
    attr(
        &id("chart"),
        "aria-label",
        &(t(if s.metric_temp {
            "Temperature"
        } else {
            "Hashrate"
        }) + if s.metric_temp { " (°C)" } else { "" }
            + &if s.metric_temp {
                String::new()
            } else {
                format!(" ({unit})")
            }
            + " · "
            + &miner
            + " · "
            + &points.len().to_string()
            + " "
            + &t("readings")
            + ". "
            + &t("Use left and right arrows to inspect readings.")),
    );
    s.plot = Some(Plot {
        points,
        left,
        right,
        start,
        end,
    });
}
async fn refresh() {
    let mut version = 0;
    with(|s| version = s.version);
    let result = api("/api/remote", "GET").await;
    match result {
        Ok(data) => {
            let mut current = false;
            with(|s| {
                if s.version == version {
                    out("notice", "");
                    render(s, data);
                    current = true;
                }
            });
            if current {
                history().await;
            }
        }
        Err(error) => with(|s| {
            if s.version == version || s.access.is_none() {
                out("notice", &error);
            }
            if s.version == version {
                if let Some(mut fleet) = s.fleet.take() {
                    // Without a fresh answer nothing can be shown as online.
                    for miner in fleet["miners"].as_array_mut().into_iter().flatten() {
                        miner["online"] = false.into();
                    }
                    fleet["hashrate"] = Value::Null;
                    render(s, fleet);
                    out(
                        "updated",
                        &t("Connection failed. Last readings may be out of date."),
                    );
                }
            }
        }),
    }
    with(|s| {
        if s.access.is_some() && s.version == version {
            window().clear_timeout_with_handle(s.timer);
            s.timer = later(30000, || {
                run(async {
                    refresh().await;
                })
            });
        }
    });
}
fn open(access: Access) {
    with(|s| {
        s.version += 1;
        s.access = Some(access);
        set_value(&id("key"), "");
    });
    run(async {
        refresh().await;
    });
}
pub fn init() {
    if get("remote").is_none() {
        return;
    }
    translate();
    with(|s| {
        show_detail(s);
        render_table(s);
    });
    on_id(&id("login-form"), "submit", |event| {
        event.prevent_default();
        let value = val("key").trim().to_string();
        let key = value.len() == 64
            && value
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if key {
            forget("bdl-remote-address");
            open(Access { key: true, value });
            return;
        }
        let Some(address) = address(&value) else {
            out("notice", &t("Enter the payout address set on your miners."));
            return;
        };
        if checked(&id("remember")) {
            store("bdl-remote-address", &address);
        } else {
            forget("bdl-remote-address");
        }
        open(Access {
            key: false,
            value: address,
        });
    });
    click(&id("logout"), || {
        forget("bdl-remote-address");
        with(lock_state);
        focus(&id("key"));
    });
    on_id(&id("history-miner"), "change", |_| {
        run(async {
            history().await;
        })
    });
    for button in all("#remote [data-hours]") {
        let value = button
            .get_attribute("data-hours")
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(24);
        on(button.as_ref(), "click", move |_| {
            with(|s| s.hours = value);
            for el in all("#remote [data-hours]") {
                let pressed = el.get_attribute("data-hours").as_deref() == Some(&value.to_string());
                let _ = el.set_attribute("aria-pressed", if pressed { "true" } else { "false" });
            }
            run(async {
                history().await;
            })
        });
    }
    click(&id("metric"), || {
        with(|s| {
            s.metric_temp = !s.metric_temp;
            s.hover = None;
            headline(s);
            draw(s);
        })
    });
    click(&id("detail-link"), || {
        let mut open = false;
        with(|s| {
            s.detail = !s.detail;
            open = s.detail;
            show_detail(s);
        });
        if open {
            if let Some(section) = get(&id("history")) {
                let _ = call(&section, "scrollIntoView", &[js(&json!({"block":"start"}))]);
            }
        }
    });
    for button in all("#remote [data-tab]") {
        let tab = button
            .get_attribute("data-tab")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        on(button.as_ref(), "click", move |_| with(|s| set_tab(s, tab)));
        on(button.as_ref(), "keydown", move |event| {
            let Some(key) = event.dyn_ref::<web_sys::KeyboardEvent>().map(|e| e.key()) else {
                return;
            };
            let next = match key.as_str() {
                "ArrowRight" => (tab + 1) % 3,
                "ArrowLeft" => (tab + 2) % 3,
                "Home" => 0,
                "End" => 2,
                _ => return,
            };
            event.prevent_default();
            with(|s| set_tab(s, next));
            focus(&id(&format!("tab-{next}")));
        });
    }
    on_id(&id("search"), "input", |_| {
        with(|s| {
            s.shown = 0;
            render_table(s);
        })
    });
    click(&id("more"), || {
        with(|s| {
            s.shown = s.shown.max(PAGE) + PAGE;
            render_table(s);
        })
    });
    on_id(&id("head"), "click", |event| {
        let Some(button) = event
            .target()
            .and_then(|e| e.dyn_into::<web_sys::Element>().ok())
            .and_then(|e| e.closest("[data-sort]").ok().flatten())
        else {
            return;
        };
        let Some(column) = button
            .get_attribute("data-sort")
            .and_then(|v| v.parse::<usize>().ok())
        else {
            return;
        };
        with(|s| {
            s.sort = Some(match s.sort {
                Some((c, descending)) if c == column => (column, !descending),
                _ => (column, false),
            });
            render_table(s);
        });
        if let Some(el) = query(&format!("#rm-head [data-sort=\"{column}\"]")) {
            let _ = call(&el, "focus", &[]);
        }
    });
    on_id(&id("filter-options"), "change", |event| {
        let Some(input) = event
            .target()
            .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
        else {
            return;
        };
        with(|s| {
            s.filter = input.value();
            s.shown = 0;
            render_table(s);
        });
        remove_attr(&id("filter"), "open");
        if let Some(summary) = query("#rm-filter summary") {
            let _ = call(&summary, "focus", &[]);
        }
    });
    on(document().as_ref(), "click", |event| {
        if let (Some(filter), Some(target)) = (
            get(&id("filter")),
            event
                .target()
                .and_then(|e| e.dyn_into::<web_sys::Node>().ok()),
        ) {
            if !filter.contains(Some(&target)) {
                let _ = filter.remove_attribute("open");
            }
        }
    });
    on_id(&id("filter"), "keydown", |event| {
        if event
            .dyn_ref::<web_sys::KeyboardEvent>()
            .map(|e| e.key() == "Escape")
            .unwrap_or(false)
        {
            remove_attr(&id("filter"), "open");
            if let Some(summary) = query("#rm-filter summary") {
                let _ = call(&summary, "focus", &[]);
            }
        }
    });
    click(&id("revoke"), || {
        let mut key = false;
        with(|s| key = s.access.as_ref().map(|a| a.key).unwrap_or(false));
        if !key
            || !window()
                .confirm_with_message(&t(
                    "Erase all private history and permanently revoke this key?",
                ))
                .unwrap_or(false)
        {
            return;
        }
        run(async {
            match api("/api/remote", "DELETE").await {
                Ok(_) => {
                    with(lock_state);
                    out("notice", &t("Data erased and key revoked."));
                }
                Err(e) => out("notice", &e),
            }
        });
    });
    for name in ["bdl-language-change", "bdl-theme-change"] {
        on(document().as_ref(), name, |_| {
            translate();
            with(|s| {
                show_detail(s);
                if let Some(fleet) = s.fleet.clone() {
                    let updated = text_of(&id("updated"));
                    render(s, fleet);
                    if s.access.is_none() {
                        out("updated", &updated);
                    }
                }
                if s.series.is_some() {
                    history_stats(s);
                    draw(s);
                } else {
                    render_table(s);
                }
            });
        });
    }
    on(window().as_ref(), "resize", |_| with(draw));
    // Canvas text uses Inter once the font is ready.
    let fonts = property(&document(), "fonts");
    if let Ok(ready) = property(&fonts, "ready").dyn_into::<js_sys::Promise>() {
        run(async move {
            let _ = JsFuture::from(ready).await;
            with(draw);
        });
    }
    for name in ["pointermove", "pointerdown"] {
        on_id(&id("chart"), name, |event| {
            let Some(mouse) = event.dyn_ref::<web_sys::MouseEvent>() else {
                return;
            };
            if let Some(canvas) = get(&id("chart")) {
                let x = f64::from(mouse.client_x()) - canvas.get_bounding_client_rect().left();
                with(|s| {
                    let selected = s.plot.as_ref().and_then(|plot| {
                        if x < plot.left || x > plot.right {
                            return None;
                        }
                        plot.points
                            .iter()
                            .min_by(|a, b| {
                                let map = |p: &Point| {
                                    plot.left
                                        + (plot.right - plot.left) * (p.t - plot.start)
                                            / (plot.end - plot.start)
                                };
                                (map(a) - x).abs().total_cmp(&(map(b) - x).abs())
                            })
                            .map(|p| p.index)
                    });
                    s.hover = selected;
                    draw(s);
                });
            }
        });
    }
    for name in ["pointerleave", "blur"] {
        on_id(&id("chart"), name, |_| {
            with(|s| {
                s.hover = None;
                draw(s);
            })
        });
    }
    on_id(&id("chart"), "keydown", |event| {
        let Some(key) = event.dyn_ref::<web_sys::KeyboardEvent>().map(|e| e.key()) else {
            return;
        };
        if !["ArrowLeft", "ArrowRight", "Home", "End"].contains(&key.as_str()) {
            return;
        }
        event.prevent_default();
        with(|s| {
            if let Some(plot) = &s.plot {
                let count = plot.points.len();
                if count == 0 {
                    return;
                }
                let index = s
                    .hover
                    .and_then(|i| plot.points.iter().position(|p| p.index == i));
                let next = match key.as_str() {
                    "Home" => 0,
                    "End" => count - 1,
                    _ => index
                        .map(|i| {
                            if key == "ArrowRight" {
                                (i + 1).min(count - 1)
                            } else {
                                i.saturating_sub(1)
                            }
                        })
                        .unwrap_or(count - 1),
                };
                s.hover = Some(plot.points[next].index);
            }
            draw(s);
        });
    });
    click(&id("export-history"), || {
        with(|s| {
            let Some(series) = &s.series else {
                return;
            };
            let mut csv="time_utc,hashrate_average_hs,hashrate_minimum_hs,hashrate_maximum_hs,temperature_average_c,temperature_maximum_c,reports,mixed_boots\r\n".to_string();
            for p in series["points"].as_array().into_iter().flatten() {
                let stamp = js_sys::Date::new(&p["t"].as_f64().unwrap_or(0.0).into())
                    .to_iso_string()
                    .as_string()
                    .unwrap_or_default();
                let fields = [
                    stamp,
                    string(&p["rate"]),
                    string(p.get("min_rate").unwrap_or(&p["rate"])),
                    string(p.get("max_rate").unwrap_or(&p["rate"])),
                    string(&p["temp"]),
                    string(&p["max_temp"]),
                    string(p.get("samples").unwrap_or(&json!(1))),
                    (p["mixed_boots"] == true).to_string(),
                ];
                csv += &fields.join(",");
                csv += "\r\n";
            }
            download(
                &csv,
                &format!("bdlminer-history-{}h.csv", series["hours"]),
                "text/csv;charset=utf-8",
            );
        })
    });
    if let Some(saved) = read_storage("bdl-remote-address").and_then(|v| address(&v)) {
        open(Access {
            key: false,
            value: saved,
        });
    }
}
fn text_of(target: &str) -> String {
    get(target)
        .and_then(|e| e.text_content())
        .unwrap_or_default()
}
