//! Reproducible headless workloads. No real input, sampling, lease or device output.
use super::{App, Event, Instant, io};
use bd_terminal::Key;
use bd_ui::surface::Surface;
use serde_json::json;

fn percentiles(mut samples: Vec<u128>) -> [u128; 3] {
    samples.sort_unstable();
    [50, 95, 99].map(|n| samples[(samples.len() * n).div_ceil(100) - 1])
}
pub fn report(app: &mut App, machine: bool) -> io::Result<String> {
    const SIZE: (usize, usize) = (120, 32);
    const COUNT: usize = 240;
    let mut samples = Vec::with_capacity(COUNT);
    // Preserve the six-page workload for direct comparison with the prior checkpoint.
    for i in 0..COUNT {
        app.page = i % 6;
        let start = Instant::now();
        std::hint::black_box(app.view(SIZE).styled_rows().map_err(io::Error::other)?);
        samples.push(start.elapsed().as_nanos());
    }
    let [p50, p95, p99] = percentiles(samples);
    let mut text = format!(
        "120×32 · {COUNT} frames per workload · p50 / p95 / p99 in ns\nGallery  {p50} / {p95} / {p99}\n"
    );
    let mut results = vec![];
    for (page, palette) in [(6, false), (6, true), (7, false)] {
        let mut surface = Surface::default();
        app.page = page;
        if palette {
            app.handle(Event::Input(Key::Char('p')), SIZE);
        }
        let cold = Instant::now();
        surface
            .draw(SIZE, app.design(), |c| app.paint(c))
            .map_err(io::Error::other)?;
        let cold = cold.elapsed().as_nanos();
        let idle = surface
            .draw(SIZE, app.design(), |c| app.paint(c))
            .map_err(io::Error::other)?
            .stats
            .encoded;
        if page == 7 {
            app.handle(Event::Input(Key::Enter), SIZE);
        }
        let mut samples = Vec::with_capacity(COUNT);
        let (mut rows, mut bytes) = (0, 0);
        for i in 0..COUNT {
            let key = match (page, i % 2) {
                (7, 0) => Key::Char('猫'),
                (7, _) => Key::Backspace,
                (_, 0) => Key::Down,
                _ => Key::Up,
            };
            let start = Instant::now();
            app.handle(Event::Input(key), SIZE);
            app.timed((i + 1 + if palette { COUNT } else { 0 }) as u64 * 250);
            let out = surface
                .draw(SIZE, app.design(), |c| app.paint(c))
                .map_err(io::Error::other)?;
            samples.push(start.elapsed().as_nanos());
            rows += out.stats.encoded;
            bytes += out.stats.bytes;
        }
        let [a, b, c] = percentiles(samples);
        let name = if palette {
            app.handle(Event::Input(Key::Esc), SIZE);
            "Monitor commands"
        } else {
            super::PAGES[page]
        };
        text.push_str(&format!(
            "{name}  {a} / {b} / {c} · {rows} rows · {bytes} bytes · idle {idle} rows\n"
        ));
        results.push(json!({"page":name,"p50_ns":a,"p95_ns":b,"p99_ns":c,"first_frame_ns":cold,"encoded_rows":rows,"encoded_bytes":bytes,"idle_rows":idle}));
    }
    if !machine {
        return Ok(text);
    }
    let result = json!({"frames":COUNT,"width":SIZE.0,"height":SIZE.1,"p50_ns":p50,"p95_ns":p95,"p99_ns":p99,"input_to_frame":results});
    Ok(format!("{result}\n"))
}
