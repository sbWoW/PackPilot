import { test } from "node:test";
import assert from "node:assert/strict";
import { selectBuild } from "../scripts/release-build.mjs";

const sha = "a".repeat(40);
function fixture() {
  const repository = { id: 7, full_name: "sbWoW/PackPilot" };
  const run = {
    id: 42, event: "push", status: "completed", conclusion: "success",
    path: ".github/workflows/build.yml", head_sha: sha, head_branch: "main",
    repository, head_repository: repository,
  };
  const artifacts = ["windows-x86_64", "darwin-aarch64", "linux-x86_64"].map(
    (target, index) => ({
      id: index + 10, name: "packpilot-" + target, expired: false,
      digest: "sha256:" + "b".repeat(64),
      workflow_run: { id: 42, head_sha: sha, head_branch: "main", repository_id: 7, head_repository_id: 7 },
    }),
  );
  const get = async (path) => {
    if (path === "runs/42/artifacts") return { artifacts, total_count: artifacts.length };
    assert.equal(path, "workflows/build.yml/runs?branch=main&event=push&status=success&head_sha=" + sha);
    return { workflow_runs: [run] };
  };
  return { run, artifacts, get };
}

test("pins the successful push and all three artifact IDs", async () => {
  assert.deepEqual(await selectBuild(sha, fixture().get), { run: 42, ids: [10, 11, 12] });
});

test("rejects foreign, incomplete or unrelated builds", async () => {
  for (const change of [
    { event: "pull_request" }, { head_branch: "other" }, { head_sha: "b".repeat(40) },
    { head_repository: null }, { path: "other.yml" }, { conclusion: "failure" },
    { status: "in_progress" }, { repository: { full_name: "example/other" } },
  ]) {
    const { run, get } = fixture();
    Object.assign(run, change);
    await assert.rejects(selectBuild(sha, get), /No successful/);
  }
});

test("fails closed on expired, replaced or incomplete packages", async () => {
  for (const change of [
    (a) => a.pop(), (a) => a.push(a[0]), (a) => a[0].expired = true,
    (a) => a[0].id = a[1].id, (a) => a[0].name = a[1].name,
    (a) => a[0].workflow_run.id++, (a) => a[0].workflow_run.head_repository_id++,
    (a) => a[0].workflow_run.head_sha = "b".repeat(40), (a) => a[0].digest = null,
  ]) {
    const { artifacts, get } = fixture();
    change(artifacts);
    await assert.rejects(selectBuild(sha, get), /artifact/);
  }
});
