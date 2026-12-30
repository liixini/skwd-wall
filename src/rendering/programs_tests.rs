use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;

use super::*;
use crate::rendering::wgsl_test_support::parsed_wgsl;

thread_local! {
    pub(super) static CREATED: RefCell<Vec<Program>> = const { RefCell::new(Vec::new()) };
}

const FLIP_ONLY: &str = include_str!("../../shaders/flip.wgsl");
const PLAIN_BUDGET: usize = 8_000;

pub(in crate::rendering) fn created() -> Vec<Program> {
    CREATED.take()
}

fn functions(source: &str) -> BTreeSet<&str> {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("fn ")?.split('(').next())
        .filter(|name| *name != "flipped")
        .collect()
}

fn callees(block: &naga::Block, found: &mut Vec<naga::Handle<naga::Function>>) {
    for statement in block {
        match statement {
            naga::Statement::Call { function, .. } => found.push(*function),
            naga::Statement::Block(inner) => callees(inner, found),
            naga::Statement::If { accept, reject, .. } => {
                callees(accept, found);
                callees(reject, found);
            }
            naga::Statement::Switch { cases, .. } => {
                for case in cases {
                    callees(&case.body, found);
                }
            }
            naga::Statement::Loop { body, continuing, .. } => {
                callees(body, found);
                callees(continuing, found);
            }
            _ => {}
        }
    }
}

fn inlined(module: &naga::Module, function: &naga::Function) -> usize {
    let mut called = Vec::new();
    callees(&function.body, &mut called);
    let below = called.iter().map(|&callee| inlined(module, &module.functions[callee]));
    function.expressions.len() + below.sum::<usize>()
}

fn weight(program: Program) -> usize {
    let blueprint = program.blueprint();
    let module = parsed_wgsl(blueprint.label, blueprint.source);
    let entry = module
        .entry_points
        .iter()
        .find(|entry| entry.name == blueprint.entry)
        .expect("fragment entry");
    inlined(&module, &entry.function)
}

#[test]
fn plain_cards_never_flip() {
    let flip_only = functions(FLIP_ONLY);
    assert!(flip_only.contains("flip_color"));
    let plain = functions(Program::Cards.blueprint().source);
    let shared: Vec<_> = plain.intersection(&flip_only).collect();
    assert!(shared.is_empty(), "{shared:?}");
}

#[test]
fn plain_cards_stay_small() {
    let plain = weight(Program::Cards);
    assert!(plain <= PLAIN_BUDGET, "{plain} expressions");
}

#[test]
fn labels_are_unique() {
    let labels: BTreeSet<_> =
        Program::ALL.iter().map(|program| program.blueprint().label).collect();
    assert_eq!(labels.len(), Program::ALL.len());
}

fn sources(directory: &Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(directory).expect("source directory") {
        let path = entry.expect("source entry").path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn only_programs_build_pipelines() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    sources(&root, &mut found);
    let calls = ["render", "compute"].map(|kind| format!(".create_{kind}_pipeline("));
    let builders: Vec<_> = found
        .iter()
        .filter(|path| {
            let text = std::fs::read_to_string(path).expect("source file");
            calls.iter().any(|call| text.contains(call.as_str()))
        })
        .map(|path| path.strip_prefix(&root).expect("inside src").to_owned())
        .collect();
    assert_eq!(builders, [Path::new("rendering/programs.rs")]);
}
