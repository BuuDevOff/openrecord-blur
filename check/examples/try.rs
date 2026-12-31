//! `try <jobs.json>`: pictures through the effect, for a look while working on
//! it. Jobs: [{"in": raw BGRA file, "w", "h", "out", "values": {}, "mask"}].
fn main() {
    let text = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let jobs: serde_json::Value = serde_json::from_str(&text).unwrap();
    let mut blur = blur_check::Blur::new(blur_check::card().unwrap());
    for job in jobs.as_array().unwrap() {
        let number = |key: &str| u32::try_from(job[key].as_u64().unwrap()).unwrap();
        let picture = blur_check::Picture {
            width: number("w"),
            height: number("h"),
            bgra: std::fs::read(job["in"].as_str().unwrap()).unwrap(),
        };
        blur.mask = (job["mask"] == true).then(|| {
            let half = |x, _| if x < 8 { [0, 0, 0, 255] } else { [255; 4] };
            blur.upload(&blur_check::Picture::from_fn(16, 4, half))
        });
        let values = job["values"].as_object().unwrap().iter();
        let values: Vec<_> = values
            .map(|(k, v)| (k.as_str(), v.as_str().unwrap()))
            .collect();
        let started = std::time::Instant::now();
        let made = blur.run(&picture, &values);
        if std::env::var_os("BLUR_TIMES").is_some() {
            println!("{values:?} in {:?}", started.elapsed());
        }
        std::fs::write(job["out"].as_str().unwrap(), made.bgra).unwrap();
    }
}
