#![cfg(test)]

use std::sync::{Arc, Mutex};

use super::{
    PREVIEW_H, PREVIEW_W, PreviewFrame, TransitionPreviewWorker, WAITERS, drained, end_stream,
    publish_frame,
};

impl TransitionPreviewWorker {
    pub(crate) fn feed(&self, pixels: &[u8]) {
        let generation = self.latest.lock().unwrap().generation;
        publish_frame(&self.latest, generation, pixels);
    }
}

#[test]
fn stop_clears_key() {
    let mut worker = TransitionPreviewWorker::default();
    worker.key = String::from("sand-helix\u{0}3000");
    worker.stop();
    assert!(worker.key.is_empty());
}

#[test]
fn preview_aspect_ratio() {
    assert_eq!(PREVIEW_W * 9, PREVIEW_H * 16);
}

#[test]
fn stale_generation_rejected() {
    let latest = Arc::new(Mutex::new(PreviewFrame { generation: 7, ..PreviewFrame::default() }));
    assert!(!publish_frame(&latest, 6, &[1, 2, 3, 4]));
    assert!(latest.lock().unwrap().pixels.is_none());
    assert!(publish_frame(&latest, 7, &[5, 6, 7, 8]));
    assert_eq!(latest.lock().unwrap().pixels.as_deref(), Some([5, 6, 7, 8].as_slice()));
}

fn colour_env(colours: &super::TransitionColours) -> Option<String> {
    let command =
        super::command("skwd-wall-vk".into(), &run(colours), &super::colours_json(colours))
            .unwrap();
    let (_, value) = command
        .get_envs()
        .find(|(name, _)| *name == super::TRANSITION_COLOURS_ENV)
        .expect("colour env named");
    value.map(|value| value.to_string_lossy().into_owned())
}

#[test]
fn command_carries_colours() {
    let mut colours = super::TransitionColours::default();
    assert_eq!(colour_env(&colours).as_deref(), Some("{}"));
    colours.0.insert(String::from("photo-cutout"), vec![[1, 2, 3], [4, 5, 6], [7, 8, 9]]);
    assert_eq!(
        colour_env(&colours).as_deref(),
        Some(r#"{"photo-cutout":[[1,2,3],[4,5,6],[7,8,9]]}"#)
    );
}

fn run(colours: &super::TransitionColours) -> super::PreviewRun<'_> {
    super::PreviewRun {
        from: "/a.png",
        to: "/b.png",
        shader: "photo-cutout",
        fill_mode: "fill",
        duration_ms: 1000,
        frame_ms: 16,
        colours,
        size: [PREVIEW_W, PREVIEW_H],
        once: false,
        analysis: None,
    }
}

#[test]
fn key_carries_colours() {
    let mut colours = super::TransitionColours::default();
    let plain = super::restart_key(&run(&colours), &super::colours_json(&colours));
    colours.0.insert(String::from("photo-cutout"), vec![[1, 2, 3]]);
    let tinted = super::restart_key(&run(&colours), &super::colours_json(&colours));
    assert_ne!(plain, tinted);
}

#[test]
fn takes_carry_analysis() {
    let directory = tempfile::tempdir().unwrap();
    let (from, to) =
        crate::infrastructure::preview::stock_pair(directory.path().to_str().unwrap()).unwrap();
    let colours = super::TransitionColours::default();
    for take in paper_control::transitions::TAKES {
        let preview = super::PreviewRun { from: &from, to: &to, shader: take.id, ..run(&colours) };
        let command = super::command("unused".into(), &preview, "{}").unwrap();
        let (_, Some(encoded)) =
            command.get_envs().find(|(key, _)| *key == paper_control::ANALYSIS_ENV).unwrap()
        else {
            panic!("analysis missing")
        };
        let pair: paper_control::TransitionAnalysis =
            serde_json::from_str(encoded.to_str().unwrap()).unwrap();
        pair.load(
            std::path::Path::new(&from),
            std::path::Path::new(&to),
            paper_control::SourceCheck::Content,
        )
        .unwrap();
    }
}

#[test]
fn ends_after_last_frame() {
    let latest = Arc::new(Mutex::new(PreviewFrame { generation: 3, ..PreviewFrame::default() }));
    assert!(publish_frame(&latest, 3, &[1, 2, 3, 4]));
    end_stream(&latest, 2);
    assert!(!drained(&latest));
    end_stream(&latest, 3);
    assert!(!drained(&latest));
    latest.lock().unwrap().pixels = None;
    assert!(drained(&latest));
}

#[test]
fn idle_worker_ended() {
    assert!(TransitionPreviewWorker::default().ended());
}

fn args(run: &super::PreviewRun<'_>) -> Vec<String> {
    let command = super::command("unused".into(), run, "{}").unwrap();
    command.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect()
}

#[test]
fn once_plays_sized() {
    let colours = super::TransitionColours::default();
    let looping = args(&run(&colours));
    assert!(!looping.contains(&String::from(super::ONCE)));
    assert!(looping.contains(&format!("{PREVIEW_W}x{PREVIEW_H}")));
    let once = super::PreviewRun { size: [1600, 900], once: true, ..run(&colours) };
    let played = args(&once);
    assert!(played.contains(&String::from(super::ONCE)));
    assert!(played.contains(&String::from("1600x900")));
    let key = |run| super::restart_key(run, "{}");
    assert_ne!(key(&run(&colours)), key(&once));
}

#[test]
fn daemon_analysis_passed() {
    let colours = super::TransitionColours::default();
    let analysis = paper_control::TransitionAnalysis {
        from: Some("/cache/a/analysis.json".into()),
        to: "/cache/b/analysis.json".into(),
        from_source: None,
        to_source: None,
    };
    let shader = paper_control::transitions::TOPO_LINES;
    let preview = super::PreviewRun { shader, analysis: Some(&analysis), ..run(&colours) };
    let command = super::command("unused".into(), &preview, "{}").unwrap();
    let (_, Some(encoded)) =
        command.get_envs().find(|(key, _)| *key == paper_control::ANALYSIS_ENV).unwrap()
    else {
        panic!("analysis missing")
    };
    let passed: paper_control::TransitionAnalysis =
        serde_json::from_str(encoded.to_str().unwrap()).unwrap();
    assert_eq!(passed, analysis);
}

#[test]
fn stop_reaps_elsewhere() {
    let child = std::process::Command::new("sleep").arg("30").spawn().expect("sleep");
    let pid = child.id();
    let mut worker = TransitionPreviewWorker::default();
    worker.child = Some(child);
    worker.stop();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let waiter = loop {
        let waiters = WAITERS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, name)) = waiters.iter().find(|(waited, _)| *waited == pid) {
            break name.clone();
        }
        drop(waiters);
        assert!(std::time::Instant::now() < deadline, "never reaped");
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    assert_eq!(waiter.as_deref(), Some(super::REAPER));
}
