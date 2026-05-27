# Worker Protocol

Workers read one JSON line from stdin and write one JSON line to stdout.

Request:

```json
{"task_id":"task-1","kind":"research.shortfall","payload":{"reason":"failure"}}
```

Response:

```json
{"task_id":"task-1","success":true,"payload":{},"error":null}
```
