import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from workers.common.worker_protocol import WorkerRequest, WorkerResponse


def handle(request: WorkerRequest) -> WorkerResponse:
    reason = request.payload.get("reason", "unspecified shortfall")
    proposal = {
        "title": f"Investigate shortfall: {reason}",
        "target_area": "workers/research_agent",
        "risk_level": "low",
        "evidence": {"reason": reason},
    }
    return WorkerResponse.ok(request.task_id, {"proposal": proposal})


def main() -> None:
    request = WorkerRequest.from_json_line(sys.stdin.readline())
    sys.stdout.write(handle(request).to_json_line())


if __name__ == "__main__":
    main()
