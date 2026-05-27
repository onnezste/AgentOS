import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from workers.common.worker_protocol import WorkerRequest, WorkerResponse


def handle(request: WorkerRequest) -> WorkerResponse:
    reason = request.payload.get("reason", "unspecified shortfall")
    target_area = request.payload.get("target_area", "workers/research_agent")
    web_support = request.payload.get("web_support", [])
    autonomous = request.payload.get("autonomous", False)

    title = f"Autonomous improvement: {reason[:120]}" if autonomous else f"Investigate shortfall: {reason[:120]}"
    risk_level = "low"
    if target_area.startswith("core") or target_area.startswith("recovery"):
        risk_level = "high"

    proposal = {
        "title": title,
        "target_area": target_area,
        "risk_level": risk_level,
        "evidence": {
            "reason": reason,
            "autonomous": autonomous,
            "web_support": web_support,
            "gap_id": request.payload.get("gap_id"),
        },
    }
    return WorkerResponse.ok(request.task_id, {"proposal": proposal})


def main() -> None:
    request = WorkerRequest.from_json_line(sys.stdin.readline())
    sys.stdout.write(handle(request).to_json_line())


if __name__ == "__main__":
    main()
