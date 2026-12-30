use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const GPU_MARKS: [&str; 3] = ["headless::", "Instance::new(", "Engine::new("];
const HEADLESS: &str = "headless.rs";
const RICH_CALL: &str = "rich_text(";
const OPEN_CALL: &str = ".request_device(";
const OPENERS: [&str; 2] = ["frontend/headless.rs", "rendering/warm.rs"];
const WORKFLOW: &str = ".forgejo/workflows/verify.yml";
const FULL_WORKFLOW: &str = ".forgejo/workflows/sweeps.yml";
const HARDWARE_LIST: &str = "scripts/hardware-tests.txt";
const BIN_FLAG: &str = "--bin skwd-wall ";
const GATE_LISTS: [&str; 6] = [
    "scripts/sweeps-pull-request.txt",
    "scripts/sweeps-nightly-settings.txt",
    "scripts/sweeps-nightly-locales.txt",
    "scripts/render-tests.txt",
    "scripts/allocation-tests.txt",
    HARDWARE_LIST,
];
const IGNORE_ATTRIBUTE: &str = "#[ignore";
const TESTS_SUITE: &str = "--suite wall.tests ";
const EXPECTED_SKIPS: &str = "--expect-skips ";

struct Func {
    file: String,
    name: String,
    body: String,
    test: bool,
    ignored: bool,
}

fn rust_files(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("read dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

fn declared(line: &str) -> Option<&str> {
    let after = line.trim_start().split_once("fn ")?;
    let head = after.0;
    if !head.is_empty()
        && !head
            .split_whitespace()
            .all(|word| word.starts_with("pub") || matches!(word, "const" | "async" | "unsafe"))
    {
        return None;
    }
    after.1.split(['(', '<']).next().map(str::trim)
}

fn functions(file: &str, source: &str) -> Vec<Func> {
    let lines: Vec<&str> = source.lines().collect();
    let mut found: Vec<Func> = Vec::new();
    let mut attrs = String::new();
    for line in &lines {
        let trimmed = line.trim_start();
        if trimmed.starts_with("#[") {
            attrs.push_str(trimmed);
            continue;
        }
        if let Some(name) = declared(line) {
            found.push(Func {
                file: file.to_string(),
                name: name.to_string(),
                body: String::new(),
                test: attrs.contains("#[test]"),
                ignored: attrs.contains("#[ignore"),
            });
            attrs.clear();
        }
        if !trimmed.is_empty() {
            attrs.clear();
        }
        if let Some(last) = found.last_mut() {
            last.body.push_str(line);
            last.body.push('\n');
        }
    }
    found
}

fn near(left: &str, right: &str) -> bool {
    parent(left) == parent(right)
}

fn parent(file: &str) -> &str {
    let dir = file.rsplit_once('/').map_or("", |(dir, _)| dir);
    dir.strip_suffix("/tests").unwrap_or(dir)
}

fn calls(body: &str, name: &str) -> bool {
    let call = format!("{name}(");
    body.match_indices(&call).any(|(at, _)| {
        body[..at]
            .chars()
            .next_back()
            .is_none_or(|prev| !(prev.is_alphanumeric() || prev == '_' || prev == '.'))
    })
}

fn scanned(folder: &str) -> Vec<Func> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    let mut all = Vec::new();
    for path in &files {
        let source = fs::read_to_string(path).expect("read source");
        let name = path.strip_prefix(&root).unwrap_or(path).display().to_string();
        let found = functions(&name, &source);
        let marked =
            source.lines().filter(|line| line.trim_start().starts_with(IGNORE_ATTRIBUTE)).count();
        assert_eq!(found.iter().filter(|func| func.ignored).count(), marked, "{name}");
        all.extend(found);
    }
    all
}

fn after<'a>(line: &'a str, flag: &str) -> Option<&'a str> {
    line.split_once(flag).map(|(_, rest)| rest)
}

fn listed(list: &str) -> Vec<String> {
    list.lines().filter_map(|line| line.split_whitespace().next()).map(str::to_owned).collect()
}

fn builds(commands: &str, list: &str, flag: &str) -> bool {
    if list == HARDWARE_LIST {
        return flag == BIN_FLAG;
    }
    let mut runs = commands.lines().filter(|line| line.contains(list)).peekable();
    runs.peek().is_some() && runs.all(|line| line.contains(flag))
}

#[test]
fn ignored_tests_gated() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path| fs::read_to_string(root.join(path)).expect("gate list");
    let gates = GATE_LISTS.map(|gate| (gate, listed(&read(gate))));
    let workflow = read(WORKFLOW);
    let commands = workflow.clone() + &read(FULL_WORKFLOW);
    let unit = scanned("src").into_iter().map(|func| (func, BIN_FLAG.to_owned()));
    let integration = scanned("tests").into_iter().map(|func| {
        let flag = format!("--test {} ", func.file.trim_end_matches(".rs"));
        (func, flag)
    });
    let all: Vec<_> = unit.chain(integration).filter(|(func, _)| func.ignored).collect();
    let strays: Vec<_> = all
        .iter()
        .filter_map(|(func, flag)| {
            let runs = |names: &Vec<String>| names.iter().any(|name| func.name.contains(name));
            let running: Vec<_> =
                gates.iter().filter(|(_, names)| runs(names)).map(|(gate, _)| *gate).collect();
            let gated = matches!(running[..], [list] if builds(&commands, list, flag));
            (!gated).then(|| format!("{}::{} {running:?}", func.file, func.name))
        })
        .collect();
    assert!(strays.is_empty(), "{strays:?}");
    let step = workflow.lines().find(|line| line.contains(TESTS_SUITE)).expect("tests step");
    let skips = after(step, EXPECTED_SKIPS).and_then(|rest| rest.split_whitespace().next());
    assert_eq!(skips, Some(all.len().to_string().as_str()), "expected skips");
}

#[test]
fn gpu_tests_stay_ignored() {
    let all = scanned("src");
    let mut reaching: BTreeSet<(String, String)> = all
        .iter()
        .filter(|func| !func.file.ends_with(HEADLESS))
        .filter(|func| GPU_MARKS.iter().any(|mark| func.body.contains(mark)))
        .map(|func| (func.file.clone(), func.name.clone()))
        .collect();
    loop {
        let before = reaching.len();
        for func in all.iter().filter(|func| !func.file.ends_with(HEADLESS)) {
            let reached = reaching
                .iter()
                .any(|(file, name)| near(file, &func.file) && calls(&func.body, name));
            if reached {
                reaching.insert((func.file.clone(), func.name.clone()));
            }
        }
        if reaching.len() == before {
            break;
        }
    }
    let loose: Vec<_> = all
        .iter()
        .filter(|func| {
            func.test && !func.ignored && reaching.contains(&(func.file.clone(), func.name.clone()))
        })
        .map(|func| format!("{}::{}", func.file, func.name))
        .collect();
    assert!(loose.is_empty(), "{loose:?}");
}

#[test]
fn no_rich_text() {
    let mut files = Vec::new();
    rust_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let strays: Vec<_> = files
        .iter()
        .filter(|path| fs::read_to_string(path).expect("source").contains(RICH_CALL))
        .collect();
    assert!(strays.is_empty(), "{strays:?}");
}

#[test]
fn tests_share_device() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    let mut openers: Vec<_> = files
        .iter()
        .filter(|path| fs::read_to_string(path).expect("source").contains(OPEN_CALL))
        .map(|path| path.strip_prefix(&root).expect("inside src").display().to_string())
        .collect();
    openers.sort();
    assert_eq!(openers, OPENERS);
}
