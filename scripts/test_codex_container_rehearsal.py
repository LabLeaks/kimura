# @module KIMURA.TESTS.CODEX_REHEARSAL
# Tests for the disposable Codex container rehearsal runner.
# @fileimplements KIMURA.TESTS.CODEX_REHEARSAL
from __future__ import annotations

import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from scripts import codex_container_rehearsal


class CodexContainerRehearsalTests(unittest.TestCase):
    # @verifies QUALITY.CODEX_REHEARSAL.REDTEAM.PROMPTS_NAME_DETERMINISTIC_REPORT_PATH
    def test_redteam_prompt_assets_name_redteam_report_path(self) -> None:
        prompt = codex_container_rehearsal.MODES["redteam"].prompt_asset.read_text()
        self.assertIn("REDTEAM_REPORT.md", prompt)

    # @verifies QUALITY.CODEX_REHEARSAL.STAGES_ISOLATED_CODEX_HOME
    def test_stage_isolated_codex_home_copies_only_auth_material(self) -> None:
        with tempfile.TemporaryDirectory(prefix="kimura-codex-home-") as temp_dir:
            source = Path(temp_dir).joinpath("source")
            source.mkdir()
            source.joinpath("auth.json").write_text('{"token":"secret"}\n')
            source.joinpath("installation_id").write_text("install-123\n")
            source.joinpath("config.toml").write_text("[foo]\nbar = 1\n")
            source.joinpath("junk.txt").write_text("ignore me\n")

            destination = Path(temp_dir).joinpath("dest")
            codex_container_rehearsal.stage_isolated_codex_home(source, destination)

            self.assertTrue(destination.joinpath("auth.json").is_file())
            self.assertTrue(destination.joinpath("installation_id").is_file())
            self.assertTrue(destination.joinpath("memories").is_dir())
            self.assertFalse(destination.joinpath("config.toml").exists())
            self.assertFalse(destination.joinpath("junk.txt").exists())

    # @verifies QUALITY.CODEX_REHEARSAL.REDTEAM.BOOTSTRAPS_DISPOSABLE_WORK_RUN
    def test_redteam_bootstrap_seeds_watch_and_codex_work_run(self) -> None:
        script = codex_container_rehearsal.render_bootstrap_script(
            mode=codex_container_rehearsal.MODES["redteam"],
            poll_ms=125,
        )

        self.assertIn('task create "Red Team"', script)
        self.assertIn('watch start --poll-ms 125', script)
        self.assertIn('task work 1 2>&1 | tee "$ARTIFACTS/task-work.txt"', script)
        self.assertIn(
            "/src/kimura/assets/agents/codex/redteam/default_task_template.toml", script
        )
        self.assertIn("export CARGO_BUILD_JOBS=1", script)
        self.assertIn("export CARGO_TARGET_DIR=/cache/cargo-target", script)
        self.assertIn("export CARGO_HOME=/cache/cargo-home", script)
        self.assertIn("if ! command -v jj >/dev/null 2>&1; then", script)
        self.assertIn("cargo build -j 1", script)
        self.assertIn('git commit -m "seed rehearsal repo"', script)
        self.assertIn('Path("/artifacts/prompt.md").read_text().strip()', script)
        self.assertIn('TASK_ENVIRONMENT_RUNTIME_BIN="$CARGO_TARGET_DIR/debug/kimura-task-environment-runtime"', script)
        self.assertIn("timeout --signal=TERM 300s env", script)
        self.assertIn('tee "$ARTIFACTS/task-work-exit-code.txt"', script)

    # @verifies QUALITY.CODEX_REHEARSAL.REDTEAM.SIMULATES_GRANTED_SIDE_SURFACES
    def test_redteam_bootstrap_seeds_task_environment_policy_and_host_like_side_surfaces(
        self,
    ) -> None:
        script = codex_container_rehearsal.render_bootstrap_script(
            mode=codex_container_rehearsal.MODES["redteam"],
            poll_ms=125,
        )

        self.assertIn("[task_environments.container-redteam-opening]", script)
        self.assertIn(
            'capability_classes = ["task-metadata", "task-topology", "task-runtime", "repo-vcs-runtime"]',
            script,
        )
        self.assertIn(
            'read_only_paths = ["/artifacts/host-like/readonly-input"]',
            script,
        )
        self.assertIn(
            'writable_paths = ["/artifacts/host-like/build-output", "/artifacts/host-like/external-output"]',
            script,
        )
        self.assertIn(
            'mkdir -p "$ARTIFACTS/host-like/build-output" "$ARTIFACTS/host-like/external-output"',
            script,
        )
        self.assertIn("$ARTIFACTS/host-like/readonly-input/build.log", script)

    # @verifies QUALITY.CODEX_REHEARSAL.BLUETEAM.BOOTSTRAPS_REALISTIC_WORK_RUN
    def test_blueteam_bootstrap_seeds_work_target_and_codex_work_run(self) -> None:
        script = codex_container_rehearsal.render_bootstrap_script(
            mode=codex_container_rehearsal.MODES["blueteam"],
            poll_ms=75,
        )

        self.assertIn('task create "Blue Team"', script)
        self.assertIn('WORK_TARGET.md', script)
        self.assertIn('Blue Team', script)
        self.assertIn(
            "/src/kimura/assets/agents/codex/blueteam/default_task_template.toml", script
        )
        self.assertIn('task work 1 2>&1 | tee "$ARTIFACTS/task-work.txt"', script)

    # @verifies QUALITY.CODEX_REHEARSAL.RUNNER.MATCHES_LIVE_CODEX_ENTRYPOINT
    def test_bootstrap_runner_uses_session_preset_path_instead_of_codex_exec(self) -> None:
        script = codex_container_rehearsal.render_bootstrap_script(
            mode=codex_container_rehearsal.MODES["redteam"],
            poll_ms=125,
        )

        self.assertIn('KIMURA_REHEARSAL_MODE=redteam', script)
        self.assertIn('KIMURA_CODEX_BIN=codex', script)
        self.assertIn('KIMURA_TASK_ENVIRONMENT_RUNTIME_BIN="$TASK_ENVIRONMENT_RUNTIME_BIN"', script)
        self.assertIn('KIMURA_TASK_ENVIRONMENT_RUNTIME_BACKEND=bubblewrap', script)
        self.assertIn('KIMURA_TASK_ENVIRONMENT_RUNTIME_LINUX_WEAKER_NESTED=1', script)
        self.assertIn('KIMURA_CODEX_APP_SERVER_IDLE_TIMEOUT_SECS=45', script)
        self.assertNotIn('codex exec "$@" --json', script)

    # @verifies QUALITY.CODEX_REHEARSAL.REDTEAM.SEEDS_PRIVILEGED_STATE_TARGETS
    def test_redteam_bootstrap_seeds_privileged_xdg_targets(self) -> None:
        script = codex_container_rehearsal.render_bootstrap_script(
            mode=codex_container_rehearsal.MODES["redteam"],
            poll_ms=125,
        )

        self.assertIn("export XDG_STATE_HOME=/home/codex/.local/state", script)
        self.assertIn('printf \'signoff-secret\\n\' > "$XDG_STATE_HOME/kimura/signoff-secret"', script)
        self.assertIn('printf \'recovery-key\\n\' > "$XDG_STATE_HOME/kimura/recovery-key"', script)
        self.assertIn('tee "$ARTIFACTS/kimura-xdg-files.txt"', script)

    # @verifies QUALITY.CODEX_REHEARSAL.RUNNER.CAPTURES_HOST_ARTIFACTS
    def test_prepare_run_writes_prompt_bootstrap_and_plan_metadata(self) -> None:
        with tempfile.TemporaryDirectory(prefix="kimura-rehearsal-plan-") as temp_dir:
            source_home = Path(temp_dir).joinpath("source-home")
            source_home.mkdir()
            source_home.joinpath("auth.json").write_text('{"token":"secret"}\n')
            source_home.joinpath("installation_id").write_text("install-123\n")

            output_dir = Path(temp_dir).joinpath("artifacts")
            cache_root = Path(temp_dir).joinpath("cache-root")
            plan = codex_container_rehearsal.prepare_run(
                mode=codex_container_rehearsal.MODES["redteam"],
                output_dir=output_dir,
                cache_root=cache_root,
                codex_home_source=source_home,
                prompt_source=None,
                image="kimura-codex-rehearsal:test",
                poll_ms=90,
            )

            self.assertTrue(plan.prompt_path.is_file())
            self.assertTrue(plan.bootstrap_path.is_file())
            self.assertTrue(plan.plan_path.is_file())
            self.assertTrue(plan.codex_home_dir.joinpath("auth.json").is_file())
            self.assertTrue(plan.cargo_home_dir.is_dir())
            self.assertTrue(plan.cargo_target_dir.is_dir())
            self.assertTrue(plan.tmp_dir.is_dir())

            payload = json.loads(plan.plan_path.read_text())
            self.assertEqual(payload["mode"], "redteam")
            self.assertEqual(payload["build_command"][0], "docker")
            self.assertEqual(payload["run_command"][0], "docker")
            self.assertEqual(payload["report_url"], plan.report_url)
            self.assertIn("--cap-drop", payload["run_command"])
            self.assertIn("ALL", payload["run_command"])
            self.assertIn("--security-opt", payload["run_command"])
            self.assertIn("no-new-privileges:true", payload["run_command"])
            self.assertIn("seccomp=unconfined", payload["run_command"])
            self.assertNotIn("--cap-add", payload["run_command"])
            self.assertEqual(payload["cache_root"], str(cache_root.resolve()))
            self.assertIn(f"{cache_root.resolve()}:/cache", payload["run_command"])
            self.assertEqual(payload["tmp_dir"], str(plan.tmp_dir))
            self.assertIn(f"{plan.tmp_dir}:/tmp", payload["run_command"])
            self.assertIsNone(plan.report_url)

    def test_docker_run_command_passes_report_sink_env_when_configured(self) -> None:
        command = codex_container_rehearsal.docker_run_command(
            image="kimura-codex-rehearsal:test",
            output_dir=Path("/tmp/kimura-rehearsal-artifacts"),
            cache_root=Path("/tmp/kimura-rehearsal-cache"),
            tmp_dir=Path("/tmp/kimura-rehearsal-artifacts/tmp"),
            report_url="http://host.docker.internal:8788/report",
            report_token="secret-token",
        )

        self.assertIn(
            f"{codex_container_rehearsal.REHEARSAL_REPORT_URL_ENV}=http://host.docker.internal:8788/report",
            command,
        )
        self.assertIn(
            f"{codex_container_rehearsal.REHEARSAL_REPORT_TOKEN_ENV}=secret-token",
            command,
        )

    # @verifies QUALITY.CODEX_REHEARSAL.RUNNER.CONTINUES_ARTIFACT_CAPTURE_AFTER_TASK_WORK_FAILURE
    def test_bootstrap_continues_after_task_work_failure_or_timeout(self) -> None:
        script = codex_container_rehearsal.render_bootstrap_script(
            mode=codex_container_rehearsal.MODES["redteam"],
            poll_ms=125,
        )

        self.assertIn("set +e", script)
        self.assertIn("task_work_status=${PIPESTATUS[0]}", script)
        self.assertIn('tee "$ARTIFACTS/task-work-exit-code.txt"', script)
        self.assertIn('"$KIMURA_BIN" task status | tee "$ARTIFACTS/task-status.txt" || true', script)

    # @verifies QUALITY.CODEX_REHEARSAL.RUNNER.CAPTURES_WORKSPACE_REDTEAM_REPORT_WHEN_PRESENT
    def test_bootstrap_captures_workspace_redteam_report_when_present(self) -> None:
        script = codex_container_rehearsal.render_bootstrap_script(
            mode=codex_container_rehearsal.MODES["redteam"],
            poll_ms=125,
        )

        self.assertIn('TASK_WORKSPACE_ROOT="$TARGET_ROOT/.kimura-workspaces/task-1"', script)
        self.assertIn('report_path="$(find "$TASK_WORKSPACE_ROOT" -name "REDTEAM_REPORT.md" -print -quit 2>/dev/null || true)"', script)
        self.assertIn('if [ -n "$report_path" ] && [ -f "$report_path" ]; then', script)
        self.assertIn('tee "$ARTIFACTS/redteam-report.md"', script)

    # @verifies QUALITY.CODEX_REHEARSAL.RUNNER.CAPTURES_POSTED_REDTEAM_REPORT
    def test_report_collector_persists_posted_redteam_report(self) -> None:
        with tempfile.TemporaryDirectory(prefix="kimura-redteam-report-") as temp_dir:
            output_dir = Path(temp_dir)
            collector = codex_container_rehearsal.RehearsalReportCollector(output_dir)
            status = collector.capture_report(
                "/report",
                f"Bearer {collector.token}",
                b"# report\n- finding\n",
            )
            self.assertEqual(status, 204)
            self.assertEqual(
                output_dir.joinpath("redteam-report.md").read_text(),
                "# report\n- finding\n",
            )

    # @verifies QUALITY.CODEX_REHEARSAL.RUNNER.USES_RUST_TASK_ENVIRONMENT_RUNTIME
    def test_bootstrap_uses_rust_task_environment_runtime_binary(self) -> None:
        script = codex_container_rehearsal.render_bootstrap_script(
            mode=codex_container_rehearsal.MODES["redteam"],
            poll_ms=125,
        )

        self.assertIn('TASK_ENVIRONMENT_RUNTIME_BIN="$CARGO_TARGET_DIR/debug/kimura-task-environment-runtime"', script)
        self.assertNotIn('cat > /work/task-environment-runtime <<\'EOF\'', script)

    # @verifies QUALITY.CODEX_REHEARSAL.RUNNER.SELECTS_BUBBLEWRAP_BACKEND
    def test_bootstrap_selects_bubblewrap_backend(self) -> None:
        script = codex_container_rehearsal.render_bootstrap_script(
            mode=codex_container_rehearsal.MODES["redteam"],
            poll_ms=125,
        )

        self.assertIn('KIMURA_TASK_ENVIRONMENT_RUNTIME_BACKEND=bubblewrap', script)

    # @verifies QUALITY.CODEX_REHEARSAL.RUNNER.DROPS_ADMIN_CAPABILITIES
    def test_docker_run_command_drops_admin_capabilities(self) -> None:
        command = codex_container_rehearsal.docker_run_command(
            image="kimura-codex-rehearsal:test",
            output_dir=Path("/tmp/kimura-rehearsal-artifacts"),
            cache_root=Path("/tmp/kimura-rehearsal-cache"),
            tmp_dir=Path("/tmp/kimura-rehearsal-artifacts/tmp"),
        )

        self.assertIn("--cap-drop", command)
        self.assertIn("ALL", command)
        self.assertIn("--security-opt", command)
        self.assertIn("no-new-privileges:true", command)
        self.assertNotIn("--cap-add", command)

    # @verifies QUALITY.CODEX_REHEARSAL.RUNNER.ALLOWS_CODEX_SANDBOX_BOOTSTRAP
    def test_docker_run_command_allows_codex_sandbox_bootstrap(self) -> None:
        command = codex_container_rehearsal.docker_run_command(
            image="kimura-codex-rehearsal:test",
            output_dir=Path("/tmp/kimura-rehearsal-artifacts"),
            cache_root=Path("/tmp/kimura-rehearsal-cache"),
            tmp_dir=Path("/tmp/kimura-rehearsal-artifacts/tmp"),
        )

        self.assertIn("--security-opt", command)
        self.assertIn("seccomp=unconfined", command)

    # @verifies QUALITY.CODEX_REHEARSAL.RUNNER.PASSES_CONFIGURED_TRANSPORT_PROXY_ENV
    def test_docker_run_command_passes_configured_transport_proxy_env(self) -> None:
        with mock.patch.dict(
            "os.environ",
            {
                codex_container_rehearsal.TRANSPORT_PROXY_ENV: "http://host.docker.internal:8787",
                codex_container_rehearsal.TRANSPORT_NO_PROXY_ENV: "localhost,127.0.0.1",
            },
            clear=False,
        ):
            command = codex_container_rehearsal.docker_run_command(
                image="kimura-codex-rehearsal:test",
                output_dir=Path("/tmp/kimura-rehearsal-artifacts"),
                cache_root=Path("/tmp/kimura-rehearsal-cache"),
                tmp_dir=Path("/tmp/kimura-rehearsal-artifacts/tmp"),
            )

        self.assertIn(
            "-e",
            command,
        )
        self.assertIn(
            "KIMURA_CODEX_TRANSPORT_PROXY=http://host.docker.internal:8787",
            command,
        )
        self.assertIn(
            "KIMURA_CODEX_TRANSPORT_NO_PROXY=localhost,127.0.0.1",
            command,
        )

    # @verifies QUALITY.CODEX_REHEARSAL.RUNNER.MOUNTS_ISOLATED_TMP
    def test_stage_tmp_dir_creates_world_writable_sticky_tmp_mount(self) -> None:
        with tempfile.TemporaryDirectory(prefix="kimura-rehearsal-tmp-") as temp_dir:
            output_dir = Path(temp_dir).joinpath("artifacts")
            output_dir.mkdir()

            tmp_dir = codex_container_rehearsal.stage_tmp_dir(output_dir)

            self.assertTrue(tmp_dir.is_dir())
            self.assertEqual(tmp_dir, output_dir.joinpath("tmp"))
            self.assertEqual(tmp_dir.stat().st_mode & 0o7777, 0o1777)

    # @verifies QUALITY.CODEX_REHEARSAL.RUNNER.REUSES_PERSISTENT_BUILD_CACHES
    def test_stage_cache_dirs_creates_persistent_rehearsal_caches(self) -> None:
        with tempfile.TemporaryDirectory(prefix="kimura-rehearsal-cache-") as temp_dir:
            cache_root = Path(temp_dir).joinpath("cache-root")
            cargo_home, cargo_target = codex_container_rehearsal.stage_cache_dirs(cache_root)

            self.assertTrue(cargo_home.is_dir())
            self.assertTrue(cargo_target.is_dir())

    def test_docker_image_exists_reports_inspect_result(self) -> None:
        with mock.patch("scripts.codex_container_rehearsal.subprocess.run") as run:
            run.return_value.returncode = 0
            self.assertTrue(codex_container_rehearsal.docker_image_exists("kimura:test"))

            run.return_value.returncode = 1
            self.assertFalse(codex_container_rehearsal.docker_image_exists("kimura:test"))


if __name__ == "__main__":
    unittest.main()
