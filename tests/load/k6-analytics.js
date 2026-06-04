import http from "k6/http";
import { check, sleep } from "k6";

export const options = {
  stages: [
    { duration: "30s", target: 30 },
    { duration: "1m", target: 30 },
    { duration: "30s", target: 0 },
  ],
  thresholds: {
    http_req_duration: ["p(95)<1000"],
  },
};

export default function () {
  const res = http.get(
    "http://localhost/api/v1/analytics/delivery-stats",
    {
      headers: { Authorization: "Bearer test-token" },
    }
  );
  check(res, {
    "status is 200": (r) => r.status === 200,
  });
  sleep(1);
}
