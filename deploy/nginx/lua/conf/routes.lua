-- Dynamic routing table (reloadable without restart)
-- In production, this could be loaded from Dragonfly or a config service

local _M = {}

-- Route patterns mapped to upstream services
_M.routes = {
    -- REST API routes
    ["/api/v1/routes"]    = { upstream = "router_svc",            timeout = 30 },
    ["/api/v1/packets"]   = { upstream = "packet_store_svc",      timeout = 60 },
    ["/api/v1/analytics"] = { upstream = "analytics_svc",         timeout = 60 },
    ["/api/v1/auth"]      = { upstream = "auth_svc",              timeout = 30 },
    ["/api/v1/vector"]    = { upstream = "vector_index_svc",      timeout = 30 },
    ["/api/v1/ml"]        = { upstream = "federated_learner_svc", timeout = 120 },
}

-- Rate limit tiers (requests per second per tenant)
_M.rate_limits = {
    default  = { rate = 100,  burst = 200  },
    premium  = { rate = 1000, burst = 2000 },
    enterprise = { rate = 5000, burst = 10000 },
}

-- Match a request path to a route definition
function _M.match(path)
    for pattern, config in pairs(_M.routes) do
        if path:find(pattern, 1, true) == 1 then
            return config
        end
    end
    return nil
end

-- Get rate limit config for a tenant tier
function _M.get_rate_limit(tier)
    return _M.rate_limits[tier] or _M.rate_limits.default
end

return _M
