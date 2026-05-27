import unittest

from workers.common.worker_protocol import WorkerRequest, WorkerResponse


class WorkerProtocolTests(unittest.TestCase):
    def test_worker_request_roundtrip(self):
        request = WorkerRequest(
            task_id="task-1",
            kind="research.shortfall",
            payload={"reason": "failure"},
        )
        encoded = request.to_json_line()
        decoded = WorkerRequest.from_json_line(encoded)
        self.assertEqual(decoded.task_id, "task-1")
        self.assertEqual(decoded.kind, "research.shortfall")
        self.assertEqual(decoded.payload["reason"], "failure")

    def test_worker_response_success_json_line(self):
        response = WorkerResponse.ok(task_id="task-1", payload={"proposal": "created"})
        encoded = response.to_json_line()
        decoded = WorkerResponse.from_json_line(encoded)
        self.assertTrue(decoded.success)
        self.assertEqual(decoded.payload["proposal"], "created")
