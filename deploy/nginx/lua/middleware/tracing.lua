-- OpenTelemetry Trace Context Injection Middleware
-- Injects W3C Trace Context headers for distributed tracing

local _M = {}

-- Generate a random trace ID (32 hex chars)
local function generate_trace_id()
    local chars = "0123456789abcdef"
    local trace_id = ""
    for i = 1, 32 do
        local r = math.random(1, #chars)
        trace_id = trace_id .. chars:sub(r, r)
    end
    return trace_id
end

-- Generate a random span ID (16 hex chars)
local function generate_span_id()
    local chars = "0123456789abcdef"
    local span_id = ""
    for i = 1, 16 do
        local r = math.random(1, #chars)
        span_id = span_id .. chars:sub(r, r)
    end
    return span_id
end

function _M.run()
    -- Seed random number generator
    math.randomseed(ngx.now() * 1000)

    -- Check for incoming trace context (W3C Traceparent)
    local traceparent = ngx.req.get_headers()["traceparent"]
    local trace_id, span_id, parent_span_id

    if traceparent then
        -- Parse existing traceparent: version-trace_id-parent_span_id-trace_flags
        local parts = {}
        for part in traceparent:gmatch("[^-]+") do
            parts[#parts + 1] = part
        end

        if #parts >= 3 then
            trace_id = parts[2]
            parent_span_id = parts[3]
        end
    end

    -- Generate new IDs if not provided
    if not trace_id or #trace_id ~= 32 then
        trace_id = generate_trace_id()
    end
    span_id = generate_span_id()

    -- Build traceparent header (W3C format)
    local new_traceparent = string.format("00-%s-%s-01", trace_id, span_id)

    -- Set trace context headers
    ngx.req.set_header("traceparent", new_traceparent)
    ngx.req.set_header("X-Trace-ID", trace_id)
    ngx.req.set_header("X-Span-ID", span_id)

    if parent_span_id then
        ngx.req.set_header("X-Parent-Span-ID", parent_span_id)
    end

    -- Also set Baggage header if present
    local baggage = ngx.req.get_headers()["baggage"]
    if baggage then
        ngx.req.set_header("Baggage", baggage)
    end

    ngx.log(ngx.DEBUG, "[tracing] trace_id=", trace_id, " span_id=", span_id)
end

return _M
