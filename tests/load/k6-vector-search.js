import http from "k6/http";
import { check, sleep } from "k6";

export const options = {
  stages: [
    { duration: "30s", target: 20 },
    { duration: "1m", target: 20 },
    { duration: "30s", target: 0 },
  ],
  thresholds: {
    http_req_duration: ["p(95)<500"],
  },
};

export default function () {
  const payload = JSON.stringify({
    source_node: "earth",
    destination_node: "mars",
    limit: 5,
    min_similarity: 0.5,
  });

  const params = {
    headers: {
      "Content-Type": "application/json",
      Authorization: "Bearer test-token",
    },
  };

  const res = http.post(
    "http://localhost/api/v1/vector/search",
    payload,
    params
  );
  check(res, {
    "status is 200": (r) => r.status === 200,
  });
  sleep(0.5);
}
