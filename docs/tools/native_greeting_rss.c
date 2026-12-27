#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static const char expected[] = "Hello, SoulForge!\n";
static void fail(const char *reason) { fprintf(stderr, "%s\n", reason); exit(1); }
static uint64_t now_ns(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t) != 0) fail("clock failed");
    return (uint64_t)t.tv_sec * UINT64_C(1000000000) + (uint64_t)t.tv_nsec;
}
static void matching_file(const char *path, const char *want) {
    char buffer[sizeof expected + 1];
    FILE *file = fopen(path, "rb");
    if (!file) fail("capture missing");
    size_t count = fread(buffer, 1, sizeof buffer, file);
    if (ferror(file) || fclose(file) || count != strlen(want) || memcmp(buffer, want, count))
        fail("output or stderr differs");
}
struct sample { uint64_t elapsed; long rss; };
static struct sample measure(char *const args[], const char *want) {
    int out = open("/tmp/bench/stdout", O_WRONLY|O_CREAT|O_TRUNC|O_CLOEXEC, 0600);
    int err = open("/tmp/bench/stderr", O_WRONLY|O_CREAT|O_TRUNC|O_CLOEXEC, 0600);
    if (out < 0 || err < 0) fail("capture open failed");
    uint64_t start = now_ns();
    pid_t pid = fork();
    if (pid < 0) fail("fork failed");
    if (!pid) {
        if (dup2(out, STDOUT_FILENO) < 0 || dup2(err, STDERR_FILENO) < 0) _exit(120);
        close(out); close(err);
        char *const env[] = {"PATH=/usr/local/bin:/usr/bin:/bin", "LANG=C.UTF-8", NULL};
        execve(args[0], args, env);
        _exit(121);
    }
    close(out); close(err);
    int status;
    struct rusage usage;
    pid_t done;
    do { done = wait4(pid, &status, 0, &usage); } while (done < 0 && errno == EINTR);
    uint64_t end = now_ns();
    if (done != pid || !WIFEXITED(status) || WEXITSTATUS(status) || usage.ru_maxrss < 0 || end <= start)
        fail("child wait failed");
    matching_file("/tmp/bench/stdout", want);
    matching_file("/tmp/bench/stderr", "");
    return (struct sample){end-start, usage.ru_maxrss};
}
static void print_sample(struct sample s) {
    printf("{\"elapsed_ns\":%" PRIu64 ",\"peak_child_rss_kib\":%ld,\"exit\":0}", s.elapsed, s.rss);
}
int main(int argc, char **argv) {
    if (argc == 2 && strcmp(argv[1], "--cal-small") == 0) return 0;
    if (argc == 2 && strcmp(argv[1], "--cal-large") == 0) {
        size_t n = 32U * 1024U * 1024U;
        volatile unsigned char *p = malloc(n);
        if (!p) return 2;
        for (size_t i = 0; i < n; i += 4096) p[i] = (unsigned char)i;
        free((void *)p);
        return 0;
    }
    if (argc != 1) return 3;
    char *const small[] = {"/tmp/bench/measure", "--cal-small", NULL};
    char *const large[] = {"/tmp/bench/measure", "--cal-large", NULL};
    char *const py[] = {"/usr/local/bin/python", "-I", "-B", "/tmp/bench/greeting.py", NULL};
    char *const rs[] = {"/tmp/bench/greeting", NULL};
    struct sample small_s = measure(small, "");
    struct sample large_s = measure(large, "");
    if (small_s.rss > 4096 || large_s.rss < 24576 || large_s.rss - small_s.rss < 24576)
        fail("RSS calibration did not distinguish 32 MiB touched allocation");
    printf("{\"clock\":\"CLOCK_MONOTONIC\",\"memory\":\"Linux wait4 ru_maxrss KiB per child of small C launcher\",\"calibration\":{\"small\":");
    print_sample(small_s);
    printf(",\"32_mib_touched\":");
    print_sample(large_s);
    printf("},\"pairs\":[");
    for (int i = 0; i < 20; i++) {
        struct sample p, r;
        if (i % 2 == 0) { p = measure(py, expected); r = measure(rs, expected); }
        else { r = measure(rs, expected); p = measure(py, expected); }
        printf("%s{\"pair\":%d,\"order\":[\"%s\",\"%s\"],\"python\":", i ? "," : "", i+1, i%2 ? "rust" : "python", i%2 ? "python" : "rust");
        print_sample(p);
        printf(",\"rust\":");
        print_sample(r);
        printf("}");
    }
    printf("]}\n");
    return ferror(stdout) ? 4 : 0;
}
