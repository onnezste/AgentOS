from __future__ import annotations

from dataclasses import dataclass
import json
from typing import Any


@dataclass(frozen=True)
class WorkerRequest:
    task_id: str
    kind: str
    payload: dict[str, Any]

    @classmethod
    def from_json_line(cls, line: str) -> "WorkerRequest":
        data = json.loads(line)
        return cls(task_id=data["task_id"], kind=data["kind"], payload=data.get("payload", {}))

    def to_json_line(self) -> str:
        return json.dumps(
            {"task_id": self.task_id, "kind": self.kind, "payload": self.payload},
            separators=(",", ":"),
        ) + "\n"


@dataclass(frozen=True)
class WorkerResponse:
    task_id: str
    success: bool
    payload: dict[str, Any]
    error: str | None = None

    @classmethod
    def ok(cls, task_id: str, payload: dict[str, Any]) -> "WorkerResponse":
        return cls(task_id=task_id, success=True, payload=payload)

    @classmethod
    def fail(cls, task_id: str, error: str) -> "WorkerResponse":
        return cls(task_id=task_id, success=False, payload={}, error=error)

    @classmethod
    def from_json_line(cls, line: str) -> "WorkerResponse":
        data = json.loads(line)
        return cls(
            task_id=data["task_id"],
            success=data["success"],
            payload=data.get("payload", {}),
            error=data.get("error"),
        )

    def to_json_line(self) -> str:
        return json.dumps(
            {
                "task_id": self.task_id,
                "success": self.success,
                "payload": self.payload,
                "error": self.error,
            },
            separators=(",", ":"),
        ) + "\n"
