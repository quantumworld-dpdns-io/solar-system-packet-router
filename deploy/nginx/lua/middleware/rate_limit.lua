-- Per-tenant Rate Limiting Middleware
-- Uses Dragonfly/Redis-compatible shared dictionary for distributed rate limiting

local cjson = require("cjson")
local routes = require("conf.routes")

local _M = {}

-- Sliding window rate limiter using sorted sets concept
-- For simplicity, we use increment+TTL in shared dict

local function get_client_key(tenant_id, client_ip)
    if tenant_id and tenant_id ~= "" then
        return "rl:tenant:" .. tenant_id
    end
    return "rl:ip:" .. (client_ip or "unknown")
end

local function check_rate_limit(key, rate, burst)
    local dict = ngx.shared.rate_limit

    -- Try to increment the counter
    local count, err = dict:incr(key, 1, 0, 1) -- init=0, ttl=1s
    if not count then
        ngx.log(ngx.ERR, "[rate_limit] Failed to increment: ", err)
        -- Fail open — allow the request
        return true
    end

    -- If this is the first request, set the TTL
    if count == 1 then
        dict:expire(key, 1)
    end

    -- Check if over limit
    if count > burst then
        return false, count, rate
    end

    return true, count, rate
end

function _M.run()
    local path = ngx.var.uri
    local tenant_id = ngx.req.get_headers()["X-Tenant-ID"] or ""
    local client_ip = ngx.var.remote_addr

    -- Get rate limit config for this route
    local route_config = routes.match(path)
    local rate_limit_tier = "default"

    -- In production, look up tenant tier from Dragonfly
    -- For now, use default
    local limits = routes.get_rate_limit(rate_limit_tier)

    local key = get_client_key(tenant_id, client_ip)
    local allowed, count, rate = check_rate_limit(key, limits.rate, limits.burst)

    -- Set rate limit headers
    ngx.header["X-RateLimit-Limit"] = limits.burst
    ngx.header["X-RateLimit-Remaining"] = math.max(0, limits.burst - (count or 0))

    if not allowed then
        ngx.header["Retry-After"] = "1"
        ngx.status = 429
        ngx.header["Content-Type"] = "application/json"
        ngx.say(cjson.encode({
            error = "rate_limit_exceeded",
            message = "Too many requests. Limit: " .. limits.rate .. " req/s",
            retry_after = 1
        }))
        return ngx.exit(429)
    end

    ngx.log(ngx.DEBUG, "[rate_limit] key=", key, " count=", count, " limit=", limits.burst)
end

return _M
