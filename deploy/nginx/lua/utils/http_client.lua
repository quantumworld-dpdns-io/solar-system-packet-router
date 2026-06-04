-- HTTP Client Utility
-- Wraps ngx.location.capture for internal subrequests

local _M = {}

-- Make an internal subrequest to a backend service
function _M.subrequest(uri, opts)
    opts = opts or {}
    local method = opts.method or "GET"
    local body = opts.body
    local headers = opts.headers or {}

    local res = ngx.location.capture(uri, {
        method = ngx["HTTP_" .. method] or ngx.HTTP_GET,
        body = body,
        always_forward_body = true,
    })

    return {
        status = res.status,
        body = res.body,
        header = res.header,
    }
end

return _M
