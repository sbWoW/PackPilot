import { appendFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { targets } from "./build-artifacts.mjs";

const repo = "sbWoW/PackPilot";
const validId = (id) => Number.isSafeInteger(id) && id > 0;

export async function selectBuild(sha, get) {
  if (!/^[0-9a-f]{40}$/.test(sha)) throw Error("Invalid commit");
  const { workflow_runs: runs } = await get(
    "workflows/build.yml/runs?branch=main&event=push&status=success&head_sha=" + sha,
  );
  const run = runs.find((r) =>
    validId(r.id) &&
    r.repository.full_name === repo &&
    r.head_repository?.full_name === repo &&
    r.path === ".github/workflows/build.yml" &&
    r.head_branch === "main" &&
    r.head_sha === sha &&
    r.event === "push" &&
    r.status === "completed" &&
    r.conclusion === "success"
  );
  if (!run) throw Error("No successful main push build for this exact commit");

  const { artifacts, total_count } = await get("runs/" + run.id + "/artifacts");
  const expected = new Set(Object.keys(targets).map((t) => "packpilot-" + t));
  if (total_count !== expected.size || artifacts.length !== expected.size)
    throw Error("Expected one artifact per platform");
  const ids = new Set();
  for (const a of artifacts) {
    const source = a.workflow_run;
    if (
      !expected.delete(a.name) || !validId(a.id) || ids.has(a.id) ||
      a.expired !== false || !/^sha256:[0-9a-f]{64}$/.test(a.digest) ||
      source?.id !== run.id || source.head_sha !== sha ||
      source.head_branch !== "main" ||
      source.repository_id !== run.repository.id ||
      source.head_repository_id !== run.repository.id
    ) throw Error("Unexpected, missing or expired build artifact");
    ids.add(a.id);
  }
  return { run: run.id, ids: [...ids] };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const { GITHUB_REPOSITORY, GITHUB_SHA, GH_TOKEN, GITHUB_OUTPUT } = process.env;
  if (GITHUB_REPOSITORY !== repo || !GH_TOKEN || !GITHUB_OUTPUT)
    throw Error("Expected the PackPilot build environment");
  const { run, ids } = await selectBuild(GITHUB_SHA, async (path) => {
    const res = await fetch("https://api.github.com/repos/" + repo + "/actions/" + path, {
      headers: { authorization: "Bearer " + GH_TOKEN },
      redirect: "error",
    });
    if (!res.ok) throw Error("Cannot verify build metadata, HTTP " + res.status);
    return res.json();
  });
  console.log("Verified main build", run, "for", GITHUB_SHA);
  appendFileSync(GITHUB_OUTPUT, "run_id=" + run + "\nartifact_ids=" + ids.join(",") + "\n");
}
