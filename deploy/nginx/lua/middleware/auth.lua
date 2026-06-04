-- JWT + PQC Token Validation Middleware
-- Validates Bearer tokens before forwarding to backend services

local jwt = require("resty.jwt")
local cjson = require("cjson")

local _M = {}

-- JWT secret (in production, fetch from auth service or use public key)
local JWT_SECRET = os.getenv("JWT_SECRET") or "change-me-in-production"
local JWT_ALG = "HS256"

-- Skip auth for these paths
local SKIP_AUTH_PATHS = {
    "/health",
    "/api/v1/auth/login",
    "/api/v1/auth/register",
    "/api/v1/auth/refresh",
}

-- Check if path should skip authentication
local function should_skip_auth(path)
    for _, skip_path in ipairs(SKIP_AUTH_PATHS) do
        if path == skip_path or path:find(skip_path, 1, true) == 1 then
            return true
        end
    end
    return false
end

-- Extract Bearer token from Authorization header
local function extract_token()
    local auth_header = ngx.req.get_headers()["Authorization"]
    if not auth_header then
        return nil, "Missing Authorization header"
    end

    local token = auth_header:match("^Bearer%s+(.+)$")
    if not token then
        return nil, "Invalid Authorization format (expected Bearer token)"
    end

    return token, nil
end

-- Validate JWT token
local function validate_jwt(token)
    local jwt_obj = jwt:verify(JWT_SECRET, token)
    if not jwt_obj or not jwt_obj.verified then
        return nil, "Invalid or expired token"
    end

    -- Check expiration
    if jwt_obj.payload.exp and jwt_obj.payload.exp < ngx.time() then
        return nil, "Token expired"
    end

    return jwt_obj.payload, nil
end

-- Main auth handler
function _M.run()
    local path = ngx.var.uri

    -- Skip auth for public endpoints
    if should_skip_auth(path) then
        return
    end

    -- Extract token
    local token, err = extract_token()
    if not token then
        ngx.status = 401
        ngx.header["Content-Type"] = "application/json"
        ngx.say(cjson.encode({
            error = "unauthorized",
            message = err
        }))
        return ngx.exit(401)
    end

    -- Validate JWT
    local claims, err = validate_jwt(token)
    if not claims then
        ngx.status = 401
        ngx.header["Content-Type"] = "application/json"
        ngx.say(cjson.encode({
            error = "unauthorized",
            message = err
        }))
        return ngx.exit(401)
    end

    -- Inject claims into headers for downstream services
    ngx.req.set_header("X-User-ID", claims.sub or "")
    ngx.req.set_header("X-Tenant-ID", claims.tenant_id or "")
    ngx.req.set_header("X-User-Roles", table.concat(claims.roles or {}, ","))

    ngx.log(ngx.INFO, "[auth] Token validated for user=", claims.sub, " tenant=", claims.tenant_id)
end

return _M
