-- CORS Middleware
-- Handles Cross-Origin Resource Sharing headers

local _M = {}

local ALLOWED_ORIGINS = {
    ["http://localhost:3000"] = true,
    ["http://localhost:8080"] = true,
    -- Add production origins here
}

local ALLOWED_METHODS = "GET, POST, PUT, DELETE, PATCH, OPTIONS"
local ALLOWED_HEADERS = "Authorization, Content-Type, X-Tenant-ID, X-Request-ID, X-Trace-ID"
local MAX_AGE = 86400

function _M.run()
    local origin = ngx.req.get_headers()["Origin"]

    if origin and ALLOWED_ORIGINS[origin] then
        ngx.header["Access-Control-Allow-Origin"] = origin
        ngx.header["Access-Control-Allow-Credentials"] = "true"
    elseif not origin then
        -- Same-origin request, no CORS headers needed
        return
    else
        -- Unknown origin, reject
        ngx.status = 403
        ngx.header["Content-Type"] = "application/json"
        ngx.say('{"error":"forbidden","message":"Origin not allowed"}')
        return ngx.exit(403)
    end

    -- Handle preflight OPTIONS request
    if ngx.req.get_method() == "OPTIONS" then
        ngx.header["Access-Control-Allow-Methods"] = ALLOWED_METHODS
        ngx.header["Access-Control-Allow-Headers"] = ALLOWED_HEADERS
        ngx.header["Access-Control-Max-Age"] = MAX_AGE
        ngx.status = 204
        return ngx.exit(204)
    end

    -- Add Vary header for caching
    ngx.header["Vary"] = "Origin"
end

return _M
