import http from "k6/http";
import { check, sleep } from "k6";

export const options = {
  stages: [
    { duration: "30s", target: 50 },
    { duration: "1m", target: 50 },
    { duration: "30s", target: 0 },
  ],
  thresholds: {
    http_req_duration: ["p(95)<2000"],
  },
};

export default function () {
  const res = http.get(
    "http://localhost/api/v1/routes/compute?source_node=earth&destination_node=mars",
    {
      headers: { Authorization: "Bearer test-token" },
    }
  );
  check(res, {
    "status is 200": (r) => r.status === 200,
    "has route": (r) => JSON.parse(r.body).source_node !== undefined,
  });
  sleep(0.5);
}
