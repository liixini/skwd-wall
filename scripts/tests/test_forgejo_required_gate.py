import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]
VERIFY_ROOT = Path(os.environ.get("SKWD_VERIFY_ROOT", ROOT.parent / "skwd-verify"))
EXPECTED = [
    "verify.repository",
    "wall.format",
    "wall.clippy",
    "wall.deny",
    "wall.tests",
    "wall.gpu-sweeps",
    "wall.allocations",
    "wall.python",
    "wall.unsafe",
    "wall.release",
    "wall.lane",
]
WORKFLOW = ROOT / ".forgejo" / "workflows" / "verify.yml"
FULL_WORKFLOW = ROOT / ".forgejo" / "workflows" / "sweeps.yml"
SWEEP_LISTS = (
    "scripts/sweeps-pull-request.txt",
    "scripts/sweeps-nightly-settings.txt",
    "scripts/sweeps-nightly-locales.txt",
    "scripts/render-tests.txt",
)
FULL_JOBS = {
    "settings": {"wall.full-settings-sweeps": (SWEEP_LISTS[1], SWEEP_LISTS[0])},
    "locales": {"wall.full-locale-sweeps": (SWEEP_LISTS[2],)},
    "renders": {
        "wall.full-renders": (SWEEP_LISTS[3],),
        "wall.full-allocations": ("scripts/allocation-tests.txt",),
    },
}
PINNED_CHECKOUT = re.compile(r"repository: (\S+)\n\s+ref: ([0-9a-f]{40})\n")
PINNED_IMAGE = re.compile(r"SKWD_RUNNER_IMAGE: (\S+)")
PINNED_RUST = re.compile(r"SKWD_RUST: (\S+)")
TAG = "startsWith(github.ref, 'refs/tags/v')"
RELEASE = (
    f"(github.event_name == 'push' && {TAG}) "
    "|| (github.event_name == 'workflow_dispatch' && inputs.profile == 'release')"
)
SEED_RUNS = (
    "(github.event_name == 'push' || github.event_name == 'workflow_dispatch' "
    "|| github.event_name == 'schedule') "
    "&& github.ref == 'refs/heads/v2' "
    "&& !(github.event_name == 'workflow_dispatch' && inputs.profile == 'release')"
)
SAVE_RUNS = f"SKWD_CACHE_SAVE: ${{{{ {SEED_RUNS} }}}}"
PROFILE_INPUT = """  workflow_dispatch:
    inputs:
      profile:
        description: Cargo profile to build and test; release runs the shipping-profile suites
        required: false
        default: ci
        type: choice
        options: [ci, release]
"""


def workflow_step(workflow, needle):
    return next(step for step in workflow.split("      - name:") if needle in step)


def listed_names(path):
    return (ROOT / path).read_text(encoding="utf-8").split()


def listed_suites(path):
    rows = (ROOT / path).read_text(encoding="utf-8").splitlines()
    return [line for raw in rows if (line := raw.strip()) and not line.startswith("#")]


def step_input(step, name):
    return re.search(rf"(?m)^\s+{name}: (.+)$", step).group(1)


CACHE_WRITERS = {
    ("push", "refs/heads/v2", "ci"): True,
    ("schedule", "refs/heads/v2", "ci"): True,
    ("workflow_dispatch", "refs/heads/v2", "ci"): True,
    ("workflow_dispatch", "refs/heads/v2", "release"): False,
    ("workflow_dispatch", "refs/heads/feature", "ci"): False,
    ("push", "refs/heads/feature", "ci"): False,
    ("push", "refs/tags/v1.0.0", "ci"): False,
    ("pull_request", "refs/pull/1/head", "ci"): False,
}


def saves_cache(expression, event, ref, profile):
    code = expression.replace("&&", " and ").replace("||", " or ")
    code = re.sub(r"!(?!=)", " not ", code).replace("startsWith(", "starts_with(")
    code = code.replace("github.event_name", repr(event)).replace("github.ref", repr(ref))
    code = code.replace("inputs.profile", repr(profile))
    return eval(code, {"starts_with": str.startswith})


class ForgejoRequiredGateTests(unittest.TestCase):
    def test_only_trunk_writes_cache(self):
        workflow = WORKFLOW.read_text(encoding="utf-8")
        expression = re.search(r"SKWD_CACHE_SAVE: \$\{\{ (.+) \}\}", workflow).group(1)
        wrong = [case for case, saves in CACHE_WRITERS.items() if saves_cache(expression, *case) is not saves]
        self.assertEqual(wrong, [])

    def test_storage_precedes_checkout(self):
        workflow = (ROOT / ".forgejo" / "workflows" / "verify.yml").read_text(
            encoding="utf-8"
        )
        self.assertLess(
            workflow.index("- name: Prepare temporary storage"),
            workflow.index("- name: Check out Wall"),
        )
        self.assertIn("working-directory: ${{ github.workspace }}", workflow)
        for name in ("TMPDIR", "TMP", "TEMP", "RUNNER_TEMP"):
            self.assertIn(f"{name}: /var/tmp/skwd-verify-tmp-", workflow)
        self.assertIn('findmnt -n -o FSTYPE -T "$TMPDIR"', workflow)
        self.assertIn('""|tmpfs|ramfs) exit 1', workflow)
        self.assertIn('df -h "$TMPDIR"', workflow)

    def test_sweeps_run_real_tests(self):
        names = [name for listed in SWEEP_LISTS for name in listed_names(listed)]
        self.assertEqual(len(names), len(set(names)))
        sources = "\n".join(
            path.read_text(encoding="utf-8")
            for tree in ("src", "tests")
            for path in (ROOT / tree).rglob("*.rs")
        )
        missing = [
            name
            for name in names
            if not re.search(rf'#\[ignore = "[^"]*"\]\nfn {name}\(\)', sources)
        ]
        self.assertEqual(missing, [])

    def test_pull_request_lists(self):
        workflow = WORKFLOW.read_text(encoding="utf-8")
        self.assertIn(
            "--ignored $(cat scripts/sweeps-pull-request.txt)\n",
            workflow_step(workflow, "--suite wall.gpu-sweeps "),
        )
        self.assertIn(
            "$(cat scripts/allocation-tests.txt)\n",
            workflow_step(workflow, "--suite wall.allocations "),
        )

    def test_full_run_lists(self):
        workflow = FULL_WORKFLOW.read_text(encoding="utf-8")
        jobs = re.split(r"(?m)^  (\w+):\n", workflow.split("\njobs:\n")[1])[1:]
        blocks = dict(zip(jobs[::2], jobs[1::2]))
        self.assertEqual(list(blocks), list(FULL_JOBS))
        for job, suites in FULL_JOBS.items():
            block = blocks[job]
            manifest = f"scripts/ci-nightly-{job}-manifest.txt"
            self.assertEqual(listed_suites(manifest), list(suites))
            self.assertIn(f"--manifest {manifest} --strict-extra", block)
            self.assertIn(f"name: wall-sweeps-{job}-", block)
            for suite, lists in suites.items():
                self.assertEqual(workflow.count(f"--suite {suite} "), 1, suite)
                step = workflow_step(block, f"--suite {suite} ")
                self.assertIn(f"$(cat {' '.join(lists)})\n", step, suite)

    def test_full_run_triggers(self):
        workflow = FULL_WORKFLOW.read_text(encoding="utf-8")
        self.assertIn("on:\n  push:\n    tags: ['v*']\n  schedule:\n    - cron: ", workflow)
        self.assertIn(PROFILE_INPUT, workflow)
        self.assertNotIn("pull_request", workflow)
        self.assertIn(f"SKWD_CARGO_PROFILE: ${{{{ ({RELEASE}) && 'release' || 'ci' }}}}", workflow)

    def test_full_run_pins(self):
        required = WORKFLOW.read_text(encoding="utf-8")
        full = FULL_WORKFLOW.read_text(encoding="utf-8")
        for pin in (PINNED_CHECKOUT, PINNED_IMAGE, PINNED_RUST):
            self.assertEqual(set(pin.findall(full)), set(pin.findall(required)), pin.pattern)

    def test_workflow_emits_and_aggregates_every_required_suite(self):
        workflow = (ROOT / ".forgejo" / "workflows" / "verify.yml").read_text(
            encoding="utf-8"
        )
        self.assertIn("push:\n    branches: [v2]\n    tags: ['v*']\n", workflow)
        self.assertNotIn("push:\n    branches: [main]", workflow)
        self.assertEqual(listed_suites("scripts/ci-required-manifest.txt"), EXPECTED)
        for suite in EXPECTED:
            self.assertEqual(workflow.count(f"--suite {suite} "), 1, suite)
        self.assertIn("SKWD_VERIFY_ROOT: ../skwd-verify", workflow)
        self.assertIn(
            'if: always()\n        run: python3 "$SKWD_VERIFY_ROOT/scripts/ci-report.py" aggregate',
            workflow,
        )
        self.assertIn("--strict-extra", workflow)
        self.assertIn("retention-days: 14", workflow)
        self.assertIn("actions/upload-artifact@c6a3b2bd78b3985e4b2f15397fec357f0fd808de", workflow)

    def test_provenance_records_revision_image_and_toolchains(self):
        with tempfile.TemporaryDirectory(prefix="skwd-ci-provenance-") as directory:
            destination = Path(directory) / "provenance.json"
            environment = os.environ.copy()
            environment.update(
                {
                    "GITHUB_REPOSITORY": "liixini/skwd-wall",
                    "GITHUB_SHA": "a" * 40,
                    "GITHUB_REF": "refs/heads/main",
                    "GITHUB_EVENT_NAME": "push",
                    "RUNNER_NAME": "fixture",
                    "RUNNER_OS": "Linux",
                    "RUNNER_ARCH": "X64",
                }
            )
            subprocess.run(
                [
                    sys.executable,
                    str(VERIFY_ROOT / "scripts" / "ci-provenance.py"),
                    "--out",
                    str(destination),
                    "--runner-image",
                    "sha256:" + "b" * 64,
                    "--toolchains",
                ],
                cwd=ROOT,
                env=environment,
                check=True,
            )
            provenance = json.loads(destination.read_text(encoding="utf-8"))
            self.assertEqual(provenance["schema"], 1)
            self.assertEqual(provenance["revision"], "a" * 40)
            self.assertEqual(provenance["runner_image"], "sha256:" + "b" * 64)
            self.assertNotIn("runnerImage", provenance)
            self.assertEqual(set(provenance["toolchains"]), {"rustc", "cargo", "python"})

    def test_blocked_suites_skip_pipe(self):
        workflow = WORKFLOW.read_text(encoding="utf-8")
        step = workflow_step(workflow, "Record blocked suites")
        self.assertNotRegex(step, r"\|\s*grep -q")
        self.assertIn('grep -qxF -- "$suite" <<<"$present"', step)

    def test_cache_saves_outside_prs(self):
        workflow = WORKFLOW.read_text(encoding="utf-8")
        self.assertIn(SAVE_RUNS, workflow)
        self.assertNotRegex(workflow, r"actions/cache@")
        restore = workflow_step(workflow, "Restore compiled cache")
        self.assertRegex(
            step_input(restore, "restore-keys"), r"^\$\{\{ env\.SKWD_CACHE_SAVE != 'true' && "
        )
        check = workflow_step(workflow, "Check compiled output")
        self.assertIn("env.SKWD_CACHE_SAVE == 'true'", check)
        self.assertIn("steps.compiled-cache.outputs.cache-hit != 'true'", check)
        save = workflow_step(workflow, "Save compiled cache")
        self.assertIn("steps.compiled.outputs.present == 'true'", save)
        self.assertEqual(step_input(save, "key"), "${{ steps.compiled-cache.outputs.cache-primary-key }}")
        self.assertEqual(step_input(save, "path"), step_input(restore, "path"))

    def test_cold_cache_runs_gate(self):
        workflow = WORKFLOW.read_text(encoding="utf-8")
        restore = workflow_step(workflow, "Restore compiled cache")
        lookup = workflow_step(workflow, "Look up the compiled cache")
        self.assertEqual(step_input(lookup, "key"), step_input(restore, "key"))
        self.assertEqual(step_input(lookup, "path"), step_input(restore, "path"))
        self.assertIn("lookup-only: true", lookup)
        self.assertIn("warm: ${{ steps.compiled.outputs.cache-hit == 'true' }}", workflow)
        gate = workflow.split("\n  verify:\n")[1]
        self.assertIn("needs: [cache]", gate)
        condition = re.search(r"(?m)^    if: (.+)$", gate).group(1)
        self.assertTrue(condition.startswith("${{ !cancelled() && "), condition)
        self.assertIn("needs.cache.outputs.warm != 'true'", condition)

    def test_tags_run_release_profile(self):
        workflow = WORKFLOW.read_text(encoding="utf-8")
        self.assertIn(f"SKWD_CARGO_PROFILE: ${{{{ ({RELEASE}) && 'release' || 'ci' }}}}", workflow)
        self.assertNotRegex(workflow, r"--release\b|target/release")
        commands = re.findall(r"cargo (?:build|test) [^\n]+", workflow)
        self.assertTrue(commands)
        for command in commands:
            self.assertIn('--profile "$SKWD_CARGO_PROFILE"', command)
        for key in re.findall(r"key: (wall-.+)", workflow):
            self.assertIn("${{ env.SKWD_CARGO_PROFILE }}", key)
        restore = workflow_step(workflow, "Restore compiled cache")
        self.assertIn("env.SKWD_CARGO_PROFILE", step_input(restore, "restore-keys"))
        self.assertIn('if [ -d "target/$SKWD_CARGO_PROFILE" ]; then', workflow_step(workflow, "Check compiled output"))
        self.assertIn(f"    if: {SEED_RUNS}\n", workflow.split("\n  verify:\n")[0])
        gate = re.search(r"(?m)^    if: (.+)$", workflow.split("\n  verify:\n")[1]).group(1)
        self.assertTrue(gate.startswith(f"${{{{ !cancelled() && ({TAG} || "), gate)

    def test_dispatch_picks_profile(self):
        workflow = WORKFLOW.read_text(encoding="utf-8")
        self.assertIn(PROFILE_INPUT, workflow)
        self.assertEqual(workflow.count(RELEASE), 1)
        self.assertEqual(workflow.count(SEED_RUNS), 2)
        gate = re.search(r"(?m)^    if: (.+)$", workflow.split("\n  verify:\n")[1]).group(1)
        self.assertIn(f"{TAG} || github.event_name != 'push' || ", gate)


if __name__ == "__main__":
    unittest.main()
