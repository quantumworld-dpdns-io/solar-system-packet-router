FROM golang:1.22-alpine as builder
WORKDIR /app
COPY go.mod go.sum ./
RUN go mod download
COPY . .
RUN CGO_ENABLED=0 GOOS=linux go build -o auth-server ./cmd/auth-server

FROM alpine:3.19
RUN apk --no-cache add ca-certificates
COPY --from=builder /app/auth-server /usr/local/bin/
EXPOSE 8085
CMD ["auth-server"]
