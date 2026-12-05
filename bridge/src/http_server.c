#include "http_server.h"

#include <stdio.h>
#include <string.h>

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <winsock2.h>
#include <ws2tcpip.h>
typedef SOCKET socket_t;
#define CLOSE_SOCKET closesocket
#define SOCKET_ERROR_VALUE INVALID_SOCKET
#else
#include <arpa/inet.h>
#include <errno.h>
#include <netinet/in.h>
#include <sys/socket.h>
#include <unistd.h>
typedef int socket_t;
#define CLOSE_SOCKET close
#define SOCKET_ERROR_VALUE (-1)
#endif

#define REQUEST_CAPACITY 8192
#define RESPONSE_CAPACITY 2048

static int send_all(socket_t client, const char *data, size_t length)
{
    size_t sent = 0;
    while (sent < length) {
#ifdef _WIN32
        int n = send(client, data + sent, (int)(length - sent), 0);
#else
        ssize_t n = send(client, data + sent, length - sent, 0);
#endif
        if (n <= 0) return -1;
        sent += (size_t)n;
    }
    return 0;
}

static void respond(socket_t client, int status, const char *reason,
                    const char *body)
{
    char response[RESPONSE_CAPACITY];
    int body_length = (int)strlen(body);
    int header_length = snprintf(
        response, sizeof(response),
        "HTTP/1.1 %d %s\r\n"
        "Content-Type: application/json; charset=utf-8\r\n"
        "Content-Length: %d\r\n"
        "Cache-Control: no-store\r\n"
        "Connection: close\r\n"
        "X-Content-Type-Options: nosniff\r\n"
        "Access-Control-Allow-Origin: http://localhost\r\n"
        "Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n"
        "Access-Control-Allow-Headers: Content-Type\r\n"
        "\r\n",
        status, reason, body_length);

    if (header_length > 0 && (size_t)header_length < sizeof(response)) {
        (void)send_all(client, response, (size_t)header_length);
        (void)send_all(client, body, (size_t)body_length);
    }
}

static void handle_client(socket_t client)
{
    char request[REQUEST_CAPACITY];
#ifdef _WIN32
    int received = recv(client, request, (int)sizeof(request) - 1, 0);
#else
    ssize_t received = recv(client, request, sizeof(request) - 1, 0);
#endif
    if (received <= 0) return;
    request[received] = '\0';

    /* Only loopback clients are accepted by the listening socket. */
    if (strncmp(request, "GET /health ", 12) == 0) {
        respond(client, 200, "OK",
                "{\"ok\":true,\"service\":\"excodes-bridge\",\"version\":\"0.1.0\"}");
    } else if (strncmp(request, "GET /v1/runtimes ", 17) == 0) {
        respond(client, 200, "OK",
                "{\"runtimes\":[],\"note\":\"Runtime discovery is not implemented yet.\"}");
    } else if (strncmp(request, "OPTIONS ", 8) == 0) {
        respond(client, 204, "No Content", "");
    } else if (strncmp(request, "POST /v1/run ", 13) == 0) {
        respond(client, 501, "Not Implemented",
                "{\"error\":\"runner_not_implemented\",\"message\":\"Execution support is not available in this MVP.\"}");
    } else {
        respond(client, 404, "Not Found",
                "{\"error\":\"not_found\"}");
    }
}

int excodes_http_server_run(unsigned short port)
{
#ifdef _WIN32
    WSADATA wsa;
    if (WSAStartup(MAKEWORD(2, 2), &wsa) != 0) {
        fprintf(stderr, "WSAStartup failed.\n");
        return 1;
    }
#endif

    socket_t server = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    if (server == SOCKET_ERROR_VALUE) {
        fprintf(stderr, "Could not create socket.\n");
#ifdef _WIN32
        WSACleanup();
#endif
        return 1;
    }

    {
        int reuse = 1;
        (void)setsockopt(server, SOL_SOCKET, SO_REUSEADDR,
#ifdef _WIN32
                         (const char *)&reuse,
#else
                         &reuse,
#endif
                         (socklen_t)sizeof(reuse));
    }

    struct sockaddr_in address;
    memset(&address, 0, sizeof(address));
    address.sin_family = AF_INET;
    address.sin_port = htons(port);
    address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);

    if (bind(server, (struct sockaddr *)&address, sizeof(address)) != 0 ||
        listen(server, 8) != 0) {
        fprintf(stderr, "Could not bind to 127.0.0.1:%u. Is the port in use?\n",
                (unsigned int)port);
        CLOSE_SOCKET(server);
#ifdef _WIN32
        WSACleanup();
#endif
        return 1;
    }

    for (;;) {
        socket_t client = accept(server, NULL, NULL);
        if (client == SOCKET_ERROR_VALUE) {
#ifdef _WIN32
            continue;
#else
            if (errno == EINTR) continue;
            perror("accept");
            break;
#endif
        }
        handle_client(client);
        CLOSE_SOCKET(client);
    }

    CLOSE_SOCKET(server);
#ifdef _WIN32
    WSACleanup();
#endif
    return 0;
}
