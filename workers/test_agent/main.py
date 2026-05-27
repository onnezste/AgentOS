import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from workers.common.worker_protocol import WorkerRequest, WorkerResponse


def handle(request: WorkerRequest) -> WorkerResponse:
    command = request.payload.get("command")
    if not isinstance(command, list) or not command:
        return WorkerResponse.fail(request.task_id, "payload.command must be a non-empty list")
    result = subprocess.run(command, text=True, capture_output=True, check=False)
    return WorkerResponse.ok(
        request.task_id,
        {"returncode": result.returncode, "stdout": result.stdout, "stderr": result.stderr},
    )


def main() -> None:
    request = WorkerRequest.from_json_line(sys.stdin.readline())
    sys.stdout.write(handle(request).to_json_line())


if __name__ == "__main__":
    main()
