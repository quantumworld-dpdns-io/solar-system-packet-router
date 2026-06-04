-- Solar System Packet Router — Worker Initialization
-- Runs once per Nginx worker process

local _M = {}

-- Initialize shared resources
function _M.init()
    -- Initialize rate limiting counters
    local rate_limit = ngx.shared.rate_limit
    rate_limit:flush_all()

    -- Initialize health check cache
    local health = ngx.shared.health_checks
    health:flush_all()

    ngx.log(ngx.INFO, "[gateway] Worker initialized successfully")
end

_M.init()

return _M
