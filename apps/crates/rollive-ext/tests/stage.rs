mod support;

use std::collections::{BTreeMap, HashMap};
use std::time::{Duration, Instant};

use rollive_ext::{ExtFilters, ExtJob, ExtSources, ExtWorker, LoadedExtension};
use rollive_media::Frame;
use rollive_scene::{ExtensionConfig, FilterId, SourceId};

const TICK: Duration = Duration::from_millis(10);
const PATIENCE: Duration = Duration::from_secs(10);

fn config(id: &str) -> ExtensionConfig {
    ExtensionConfig {
        extension: id.into(),
        properties: BTreeMap::new(),
    }
}

#[test]
fn sources_render_at_their_manifest_rate() {
    let gradient = support::load("gradient");
    let lookup = |id: &str| (id == support::GRADIENT_ID).then(|| gradient.clone());
    let mut sources = ExtSources::default();
    let id = SourceId::new();
    let missing = SourceId::new();
    let shown = config(support::GRADIENT_ID);
    let unknown = config("nope");
    let list = [(id, &shown), (missing, &unknown)];
    assert_eq!(sources.frames(list, &lookup, Duration::ZERO).len(), 1);
    assert_eq!(sources.frames(list, &lookup, TICK).len(), 0);
    let next = Duration::from_millis(40);
    let frames = sources.frames(list, &lookup, next);
    assert_eq!(frames.len(), 1);
    assert_eq!(frames[0].0, id);
    let other = config(support::INVERT_ID);
    assert_eq!(sources.frames([(id, &other)], &lookup, next * 2).len(), 0);
    assert!(format!("{sources:?}").contains("ExtSources"));
}

#[test]
fn a_failing_source_recovers_on_a_later_frame() {
    let wat = support::module(
        &support::source_manifest("flaky", 2, 2),
        "render",
        "(if (i64.lt_s (local.get 3) (i64.const 1000)) (then unreachable))",
    );
    let flaky = support::compile(&wat).unwrap();
    let lookup = |_: &str| Some(flaky.clone());
    let mut sources = ExtSources::default();
    let id = SourceId::new();
    let shown = config("flaky");
    assert_eq!(
        sources
            .frames([(id, &shown)], &lookup, Duration::ZERO)
            .len(),
        0
    );
    let later = Duration::from_secs(2);
    assert_eq!(sources.frames([(id, &shown)], &lookup, later).len(), 1);
}

#[test]
fn filters_run_in_order_and_rerun_when_the_chain_changes() {
    let invert = support::load("invert");
    let gradient = support::load("gradient");
    let lookup = |id: &str| match id {
        support::INVERT_ID => Some(invert.clone()),
        support::GRADIENT_ID => Some(gradient.clone()),
        _ => None,
    };
    let mut filters = ExtFilters::default();
    let source = SourceId::new();
    let frame = Frame {
        width: 1,
        height: 1,
        rgba: vec![10, 20, 30, 255],
    };
    let (first, second) = (FilterId::new(), FilterId::new());
    let twice = vec![
        (first, config(support::INVERT_ID)),
        (second, config(support::INVERT_ID)),
    ];
    let out = filters.process(source, twice.clone(), frame.clone(), &lookup, TICK);
    assert_eq!(out, frame);
    let mut chains = HashMap::from([(source, twice)]);
    assert_eq!(filters.refresh(&chains, &lookup, TICK).len(), 0);

    let mut half = config(support::INVERT_ID);
    half.properties.insert("amount".into(), 0.0);
    chains.insert(
        source,
        vec![
            (first, half),
            (second, config(support::INVERT_ID)),
            (FilterId::new(), config("missing")),
            (FilterId::new(), config(support::GRADIENT_ID)),
        ],
    );
    let refreshed = filters.refresh(&chains, &lookup, TICK);
    assert_eq!(
        refreshed,
        [(
            source,
            Frame {
                width: 1,
                height: 1,
                rgba: vec![245, 235, 225, 255],
            }
        )]
    );

    let restored = filters.refresh(&HashMap::new(), &lookup, TICK);
    assert_eq!(restored, [(source, frame.clone())]);
    assert_eq!(filters.refresh(&HashMap::new(), &lookup, TICK).len(), 0);
    assert_eq!(
        filters.process(source, Vec::new(), frame.clone(), &lookup, TICK),
        frame
    );
    assert!(format!("{filters:?}").contains("ExtFilters"));
}

#[test]
fn a_reinstalled_extension_gets_a_fresh_instance() {
    let first = support::load("invert");
    let second = support::load("invert");
    let current = std::cell::RefCell::new(first);
    let lookup = |_: &str| -> Option<LoadedExtension> { Some(current.borrow().clone()) };
    let mut filters = ExtFilters::default();
    let source = SourceId::new();
    let chain = vec![(FilterId::new(), config(support::INVERT_ID))];
    let frame = Frame::solid(0x0000_00ff);
    let once = filters.process(source, chain.clone(), frame.clone(), &lookup, TICK);
    *current.borrow_mut() = second;
    assert_eq!(filters.process(source, chain, frame, &lookup, TICK), once);
}

/// Collects what `worker` finishes until `done` holds for the latest picture of every source.
fn finished_until(
    worker: &ExtWorker,
    done: impl Fn(&HashMap<SourceId, Frame>) -> bool,
) -> HashMap<SourceId, Frame> {
    let start = Instant::now();
    let mut latest = HashMap::new();
    while !done(&latest) {
        assert!(
            start.elapsed() < PATIENCE,
            "the extension thread never finished"
        );
        latest.extend(worker.take());
        std::thread::yield_now();
    }
    latest
}

#[test]
fn the_worker_filters_pictures_and_draws_sources_off_the_caller() {
    let invert = support::load("invert");
    let gradient = support::load("gradient");
    let worker = ExtWorker::default();
    let (filtered, drawn) = (SourceId::new(), SourceId::new());
    let frame = Frame {
        width: 1,
        height: 1,
        rgba: vec![10, 20, 30, 255],
    };
    worker.submit(ExtJob {
        extensions: HashMap::from([
            (support::INVERT_ID.to_string(), invert),
            (support::GRADIENT_ID.to_string(), gradient),
        ]),
        chains: HashMap::from([(
            filtered,
            vec![(FilterId::new(), config(support::INVERT_ID))],
        )]),
        sources: vec![(drawn, config(support::GRADIENT_ID))],
        uploads: vec![(filtered, frame.clone())],
        now: TICK,
    });
    let latest = finished_until(&worker, |l| {
        l.contains_key(&filtered) && l.contains_key(&drawn)
    });
    assert_eq!(
        latest[&filtered],
        Frame {
            width: 1,
            height: 1,
            rgba: vec![245, 235, 225, 255],
        }
    );
    assert!(format!("{worker:?}").contains("ExtWorker"));
}

#[test]
fn the_worker_ends_with_the_newest_picture_and_restores_it_without_filters() {
    let invert = support::load("invert");
    let worker = ExtWorker::new();
    let source = SourceId::new();
    let extensions = HashMap::from([(support::INVERT_ID.to_string(), invert)]);
    let chains = HashMap::from([(source, vec![(FilterId::new(), config(support::INVERT_ID))])]);
    let pictures = [0x0000_00ff, 0x1020_30ff, 0xffff_ffff].map(Frame::solid);
    for picture in &pictures {
        worker.submit(ExtJob {
            extensions: extensions.clone(),
            chains: chains.clone(),
            uploads: vec![(source, picture.clone())],
            now: TICK,
            ..ExtJob::default()
        });
    }
    let newest = Frame::solid(0x0000_00ff);
    finished_until(&worker, |l| l.get(&source) == Some(&newest));
    worker.submit(ExtJob {
        extensions,
        ..ExtJob::default()
    });
    let raw = pictures[2].clone();
    finished_until(&worker, |l| l.get(&source) == Some(&raw));
}
