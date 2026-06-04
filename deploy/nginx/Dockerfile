FROM openresty/openresty:1.25.3.1-alpine

LABEL maintainer="quantumworld-dpdns-io"
LABEL description="OpenResty API Gateway for Solar System Packet Router"

# Install dependencies
RUN apk add --no-cache \
    curl \
    openssl \
    ca-certificates \
    bash

# Create directories
RUN mkdir -p /etc/nginx/ssl \
    /var/log/openresty \
    /usr/local/openresty/nginx/lua

# Copy Nginx configuration
COPY nginx.conf /usr/local/openresty/nginx/conf/nginx.conf
COPY conf.d/ /etc/nginx/conf.d/

# Copy Lua modules
COPY lua/ /usr/local/openresty/nginx/lua/

# Generate self-signed cert for development
RUN openssl req -x509 -nodes -days 365 \
    -subj "/C=US/ST=Space/L=Moon/O=DTN/CN=dtn-router.local" \
    -newkey rsa:2048 \
    -keyout /etc/nginx/ssl/server.key \
    -out /etc/nginx/ssl/server.crt

# Expose ports
EXPOSE 80 443 8443

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -f http://localhost/health || exit 1

# Start OpenResty
CMD ["/usr/local/openresty/bin/openresty", "-g", "daemon off;"]
