//! Canvas renderer implemented in Rust; no JavaScript charting library.
use crate::dom::*;
use serde_json::{json, Value};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

fn line(
    ctx: &CanvasRenderingContext2d,
    group: &[(f64, f64)],
    x: &impl Fn(f64) -> f64,
    y: &impl Fn(f64) -> f64,
) {
    ctx.begin_path();
    for (index, (time, value)) in group.iter().enumerate() {
        if index > 0 {
            ctx.line_to(x(*time), y(*value));
        } else {
            ctx.move_to(x(*time), y(*value));
        }
    }
    ctx.stroke();
}
fn area(
    ctx: &CanvasRenderingContext2d,
    group: &[(f64, f64)],
    color: &str,
    floor: f64,
    x: &impl Fn(f64) -> f64,
    y: &impl Fn(f64) -> f64,
) {
    let (Some(first), Some(last)) = (group.first(), group.last()) else {
        return;
    };
    ctx.begin_path();
    ctx.move_to(x(first.0), floor);
    for (time, value) in group {
        ctx.line_to(x(*time), y(*value));
    }
    ctx.line_to(x(last.0), floor);
    ctx.close_path();
    ctx.set_fill_style_str(color);
    ctx.set_global_alpha(0.13);
    ctx.fill();
    ctx.set_global_alpha(1.0);
}
fn dot(ctx: &CanvasRenderingContext2d, x: f64, y: f64, color: &str) {
    ctx.begin_path();
    let _ = ctx.arc(x, y, 4.5, 0.0, std::f64::consts::TAU);
    ctx.set_fill_style_str(color);
    ctx.fill();
}
pub fn segments(points: &[(f64, Option<f64>)], gap_ms: f64) -> Vec<Vec<(f64, f64)>> {
    let mut groups: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut previous = None;
    for (time, value) in points {
        let Some(value) = value else {
            previous = None;
            continue;
        };
        let joined = previous.map(|p| *time - p <= gap_ms).unwrap_or(false);
        if !joined {
            groups.push(Vec::new());
        }
        groups.last_mut().unwrap().push((*time, *value));
        previous = Some(*time);
    }
    groups
}
/// Room for the axis labels of the public history, e.g. "10.86 MH/s".
pub const PLOT_LEFT: f64 = 76.0;

/// Extra layers of the public hashrate history: average, best point,
/// miners online and the inspected time.
pub struct History<'a> {
    pub miners: &'a [(f64, f64)],
    pub cursor: Option<f64>,
}

pub fn render(
    id: &str,
    points: &[(f64, Option<f64>)],
    gap_ms: f64,
    history: Option<History>,
) -> bool {
    let Some(canvas) = get(id).and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok()) else {
        return false;
    };
    let groups = segments(points, gap_ms);
    let _ = canvas.set_attribute(
        "data-readings",
        &serde_json::to_string(points).unwrap_or_default(),
    );
    let _ = canvas.set_attribute("data-segments", &groups.len().to_string());
    let valid = points.iter().filter(|(_, v)| v.is_some()).count();
    if valid < 2 {
        hidden(id, true);
        return false;
    }
    hidden(id, false);
    let width = canvas
        .parent_element()
        .map(|p| p.get_bounding_client_rect().width())
        .unwrap_or(640.0)
        .max(240.0);
    let height = canvas
        .parent_element()
        .map(|p| p.get_bounding_client_rect().height())
        .unwrap_or(200.0)
        .clamp(160.0, if history.is_some() { 440.0 } else { 350.0 });
    let scale = window().device_pixel_ratio().clamp(1.0, 3.0);
    canvas.set_width((width * scale) as u32);
    canvas.set_height((height * scale) as u32);
    let _ = canvas.style().set_property("width", &format!("{width}px"));
    let _ = canvas
        .style()
        .set_property("height", &format!("{height}px"));
    let Some(ctx) = canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok())
    else {
        return false;
    };
    let _ = ctx.scale(scale, scale);
    let dark = document()
        .document_element()
        .and_then(|r| r.get_attribute("data-theme"))
        .as_deref()
        != Some("light");
    let foreground = if dark { "#a5adbc" } else { "#5b6473" };
    let grid = if dark { "#292b30" } else { "#dcdfe5" };
    // Workspace palette: blue for the hashrate, green for the number of miners.
    let rate = if dark { "#2c80ff" } else { "#1f6fff" };
    let miners = if dark { "#00e78c" } else { "#00804f" };
    let peak = points
        .iter()
        .filter_map(|(_, v)| *v)
        .fold(1.0_f64, f64::max);
    let first = points.first().map(|p| p.0).unwrap_or(0.0);
    let end = points.last().map(|p| p.0).unwrap_or(first + 1.0);
    let left = if history.is_some() { PLOT_LEFT } else { 58.0 };
    let plot_width = width - left - 12.0;
    // The miners band sits under the hashrate and shares its time axis.
    let band = if history.is_some() { 62.0 } else { 0.0 };
    let top = if history.is_some() { 22.0 } else { 10.0 };
    let plot_height = height - 24.0 - top - if band > 0.0 { band + 26.0 } else { 0.0 };
    let bottom = top + plot_height;
    let scale_peak = if history.is_some() { peak * 1.08 } else { peak };
    let span = (end - first).max(1.0);
    let x_of = |time: f64| left + (time - first) / span * plot_width;
    let y_of = |value: f64| bottom - value / scale_peak * plot_height;
    ctx.set_font("11px 'IBM Plex Mono',monospace");
    ctx.set_line_width(1.0);
    for i in 0..=4 {
        let y = top + f64::from(i) * plot_height / 4.0;
        ctx.set_stroke_style_str(grid);
        ctx.begin_path();
        ctx.move_to(left, y);
        ctx.line_to(width - 12.0, y);
        ctx.stroke();
        ctx.set_fill_style_str(foreground);
        let _ = ctx.fill_text(
            &hash(&json!(scale_peak * (1.0 - f64::from(i) / 4.0))),
            0.0,
            y + 3.0,
        );
    }
    if history.is_some() {
        for group in &groups {
            area(&ctx, group, rate, bottom, &x_of, &y_of);
        }
    }
    ctx.set_stroke_style_str(rate);
    ctx.set_line_width(2.0);
    for group in &groups {
        line(&ctx, group, &x_of, &y_of);
    }
    if let Some(history) = &history {
        // Average and best of the readings shown, not of the whole record.
        let values: Vec<_> = points
            .iter()
            .filter_map(|(t, v)| Some((*t, (*v)?)))
            .collect();
        let average = values.iter().map(|p| p.1).sum::<f64>() / values.len() as f64;
        let dash = js_sys::Array::of2(&6.0.into(), &4.0.into());
        ctx.set_stroke_style_str(foreground);
        ctx.set_line_width(1.5);
        let _ = ctx.set_line_dash(&dash);
        ctx.begin_path();
        ctx.move_to(left, y_of(average));
        ctx.line_to(width - 12.0, y_of(average));
        ctx.stroke();
        let _ = ctx.set_line_dash(&js_sys::Array::new());
        ctx.set_fill_style_str(foreground);
        ctx.set_text_align("right");
        let _ = ctx.fill_text(
            &format!("- - {} {}", tr("moy.", "avg"), hash(&json!(average))),
            width - 12.0,
            12.0,
        );
        if let Some(best) = values.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1)) {
            let x = x_of(best.0);
            dot(&ctx, x, y_of(best.1), rate);
            ctx.set_fill_style_str(foreground);
            ctx.set_text_align(if x > width - 80.0 {
                "right"
            } else if x < 100.0 {
                "left"
            } else {
                "center"
            });
            let _ = ctx.fill_text(
                &format!("max {}", hash(&json!(best.1))),
                x,
                y_of(best.1) - 9.0,
            );
        }

        let floor = height - 24.0;
        let ceiling = floor - band;
        let most = history
            .miners
            .iter()
            .map(|p| p.1)
            .fold(1.0_f64, f64::max)
            .ceil();
        let miner_y = |value: f64| floor - value / most * band;
        ctx.set_text_align("left");
        ctx.set_fill_style_str(foreground);
        let _ = ctx.fill_text(tr("Mineurs en ligne", "Miners online"), left, ceiling - 8.0);
        ctx.set_stroke_style_str(grid);
        ctx.set_line_width(1.0);
        for (value, y) in [(most, ceiling), (0.0, floor)] {
            ctx.begin_path();
            ctx.move_to(left, y);
            ctx.line_to(width - 12.0, y);
            ctx.stroke();
            let _ = ctx.fill_text(&format(value, json!({})), 0.0, y + 3.0);
        }
        let series: Vec<_> = points
            .iter()
            .map(|(time, value)| {
                let count = history.miners.iter().find(|p| p.0 == *time).map(|p| p.1);
                (*time, value.and(count))
            })
            .collect();
        ctx.set_line_width(2.0);
        for group in segments(&series, gap_ms) {
            area(&ctx, &group, miners, floor, &x_of, &miner_y);
            ctx.set_stroke_style_str(miners);
            line(&ctx, &group, &x_of, &miner_y);
        }
        if let Some(time) = history.cursor {
            ctx.set_stroke_style_str(foreground);
            ctx.set_line_width(1.0);
            ctx.begin_path();
            ctx.move_to(x_of(time), top);
            ctx.line_to(x_of(time), floor);
            ctx.stroke();
            if let Some(value) = values.iter().find(|p| p.0 == time) {
                dot(&ctx, x_of(time), y_of(value.1), rate);
            }
        }
    }
    ctx.set_fill_style_str(foreground);
    let ticks: u32 = if history.is_none() {
        1
    } else if width < 480.0 {
        2
    } else {
        6
    };
    for i in 0..=ticks {
        let time = first + (end - first) * f64::from(i) / f64::from(ticks);
        let stamp = js_sys::Date::new(&time.into())
            .to_iso_string()
            .as_string()
            .unwrap_or_default();
        let label = crate::dom::date(
            &Value::String(stamp),
            json!({"hour":"2-digit","minute":"2-digit"}),
        );
        ctx.set_text_align(if i == 0 {
            "left"
        } else if i == ticks {
            "right"
        } else {
            "center"
        });
        let x = if i == ticks { width - 12.0 } else { x_of(time) };
        let _ = ctx.fill_text(&label, x, height - 6.0);
    }
    ctx.set_text_align("left");
    // The exact source series is also available as an accessible text alternative.
    let _ = canvas.set_attribute(
        "aria-label",
        &format!(
            "Hashrate: {}",
            hash(&json!(points.last().and_then(|p| p.1)))
        ),
    );
    let _ = canvas.set_attribute(
        "data-readings",
        &serde_json::to_string(points).unwrap_or_default(),
    );
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_reports_and_long_intervals_split_lines() {
        assert_eq!(
            segments(
                &[
                    (0.0, Some(1.0)),
                    (300000.0, Some(2.0)),
                    (1500000.0, Some(3.0))
                ],
                750000.0
            )
            .iter()
            .map(Vec::len)
            .collect::<Vec<_>>(),
            vec![2, 1]
        );
        assert_eq!(
            segments(
                &[(0.0, Some(1.0)), (300000.0, None), (600000.0, Some(3.0))],
                750000.0
            )
            .len(),
            2
        );
    }
}
