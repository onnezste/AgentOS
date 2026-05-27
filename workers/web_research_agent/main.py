import json
import os
import sys
import urllib.parse
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from workers.common.worker_protocol import WorkerRequest, WorkerResponse


def search_github(query: str) -> list[dict]:
    token = os.environ.get("GITHUB_TOKEN")
    url = "https://api.github.com/search/repositories?" + urllib.parse.urlencode(
        {"q": query, "sort": "stars", "order": "desc", "per_page": 5}
    )
    request = urllib.request.Request(
        url,
        headers={
            "Accept": "application/vnd.github+json",
            "User-Agent": "self-evolving-agent-runtime/0.1",
            **({"Authorization": f"Bearer {token}"} if token else {}),
        },
    )
    with urllib.request.urlopen(request, timeout=20) as response:
        payload = json.loads(response.read().decode("utf-8"))
    return [
        {
            "name": item.get("full_name"),
            "url": item.get("html_url"),
            "description": item.get("description"),
            "stars": item.get("stargazers_count", 0),
        }
        for item in payload.get("items", [])
    ]


def handle(request: WorkerRequest) -> WorkerResponse:
    query = request.payload.get("query", "autonomous agent runtime")
    repos = search_github(query)
    return WorkerResponse.ok(
        request.task_id,
        {"query": query, "repositories": repos, "source": "github"},
    )


def main() -> None:
    request = WorkerRequest.from_json_line(sys.stdin.readline())
    sys.stdout.write(handle(request).to_json_line())


if __name__ == "__main__":
    main()
