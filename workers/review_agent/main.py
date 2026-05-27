import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from workers.common.worker_protocol import WorkerRequest, WorkerResponse


HIGH_RISK_PREFIXES = ("core/", "crates/runtime-core/src/recovery", "configs/policy")


def handle(request: WorkerRequest) -> WorkerResponse:
    files = request.payload.get("files", [])
    high_risk = any(str(path).startswith(HIGH_RISK_PREFIXES) for path in files)
    return WorkerResponse.ok(
        request.task_id,
        {
            "risk": "high" if high_risk else "low",
            "requires_user_approval": high_risk,
            "findings": [],
        },
    )


def main() -> None:
    request = WorkerRequest.from_json_line(sys.stdin.readline())
    sys.stdout.write(handle(request).to_json_line())


if __name__ == "__main__":
    main()
