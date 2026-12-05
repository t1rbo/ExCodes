#include "http_server.h"

#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv)
{
    unsigned long port = 47831UL;

    if (argc > 2) {
        fprintf(stderr, "Usage: %s [port]\n", argv[0]);
        return EXIT_FAILURE;
    }

    if (argc == 2) {
        char *end = NULL;
        port = strtoul(argv[1], &end, 10);
        if (end == argv[1] || *end != '\0' || port == 0UL || port > 65535UL) {
            fprintf(stderr, "Invalid port: %s\n", argv[1]);
            return EXIT_FAILURE;
        }
    }

    printf("ExCodes Bridge %s\n", "0.1.0");
    printf("Local API: http://127.0.0.1:%lu\n", port);
    printf("Press Ctrl+C to stop.\n");

    return excodes_http_server_run((unsigned short)port);
}
