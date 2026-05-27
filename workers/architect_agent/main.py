import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from workers.common.worker_protocol import WorkerRequest, WorkerResponse


def handle(request: WorkerRequest) -> WorkerResponse:
    target_area = request.payload.get("target_area", "workers/research_agent")
    reason = request.payload.get("reason", "unspecified")
    web_support = request.payload.get("web_support", [])

    plan = {
        "target_area": target_area,
        "reason": reason,
        "steps": [
            "Audit current implementation in the target area",
            "Compare with external web research findings",
            "Generate minimal patch in isolated experiment",
            "Run cargo test and pytest",
            "Review risk and apply if policy allows",
        ],
        "web_support": web_support,
    }

    return WorkerResponse.ok(request.task_id, {"architect_plan": plan})


def main() -> None:
    request = WorkerRequest.from_json_line(sys.stdin.readline())
    sys.stdout.write(handle(request).to_json_line())


if __name__ == "__main__":
    main()
