import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from workers.common.worker_protocol import WorkerRequest, WorkerResponse


def handle(request: WorkerRequest) -> WorkerResponse:
    experiment_path = Path(request.payload.get("experiment_path", ""))
    target_area = request.payload.get("target_area", "workers/research_agent")
    title = request.payload.get("title", "Untitled proposal")
    evidence = request.payload.get("evidence", {})

    patches_dir = experiment_path / "patches"
    patches_dir.mkdir(parents=True, exist_ok=True)

    created = []

    if target_area == "workers/coding_agent" or "coding_agent" in target_area:
        worker_dir = patches_dir / "workers" / "coding_agent"
        worker_dir.mkdir(parents=True, exist_ok=True)
        main_py = worker_dir / "main.py"
        if not main_py.exists():
            main_py.write_text(CODING_AGENT_STUB, encoding="utf-8")
            created.append(str(main_py.relative_to(experiment_path)))

    if target_area == "workers/web_research_agent" or "web_research_agent" in target_area:
        worker_dir = patches_dir / "workers" / "web_research_agent"
        worker_dir.mkdir(parents=True, exist_ok=True)
        main_py = worker_dir / "main.py"
        if not main_py.exists():
            main_py.write_text(WEB_RESEARCH_AGENT_STUB, encoding="utf-8")
            created.append(str(main_py.relative_to(experiment_path)))

    readme = patches_dir / "README.md"
    readme.write_text(
        "\n".join(
            [
                f"# Patch Plan: {title}",
                "",
                f"Target area: `{target_area}`",
                "",
                "## Evidence",
                "```json",
                json.dumps(evidence, indent=2),
                "```",
                "",
                "## Generated artifacts",
                *[f"- {path}" for path in created],
            ]
        ),
        encoding="utf-8",
    )
    created.append(str(readme.relative_to(experiment_path)))

    manifest = {
        "target_area": target_area,
        "created_files": created,
    }
    (patches_dir / "MANIFEST.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")

    return WorkerResponse.ok(
        request.task_id,
        {
            "patch_dir": str(patches_dir),
            "created_files": created,
            "target_area": target_area,
        },
    )


CODING_AGENT_STUB = '''import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from workers.common.worker_protocol import WorkerRequest, WorkerResponse


def handle(request: WorkerRequest) -> WorkerResponse:
    return WorkerResponse.ok(request.task_id, {"status": "coding agent scaffold ready"})


def main() -> None:
    request = WorkerRequest.from_json_line(sys.stdin.readline())
    sys.stdout.write(handle(request).to_json_line())


if __name__ == "__main__":
    main()
'''

WEB_RESEARCH_AGENT_STUB = '''import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from workers.common.worker_protocol import WorkerRequest, WorkerResponse


def handle(request: WorkerRequest) -> WorkerResponse:
    query = request.payload.get("query", "autonomous agent runtime")
    return WorkerResponse.ok(
        request.task_id,
        {"query": query, "status": "web research worker scaffold ready"},
    )


def main() -> None:
    request = WorkerRequest.from_json_line(sys.stdin.readline())
    sys.stdout.write(handle(request).to_json_line())


if __name__ == "__main__":
    main()
'''


def main() -> None:
    request = WorkerRequest.from_json_line(sys.stdin.readline())
    sys.stdout.write(handle(request).to_json_line())


if __name__ == "__main__":
    main()
