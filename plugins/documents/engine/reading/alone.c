#include <stddef.h>
#include <stdint.h>

#define NOT_OPEN 8

char *realpath(const char *path, char *out) {
  (void)path;
  (void)out;
  return NULL;
}

int system(const char *command) {
  (void)command;
  return -1;
}

void *tmpfile(void) { return NULL; }

#define WASI(name) __imported_wasi_snapshot_preview1_##name

int32_t WASI(environ_get)(int32_t a, int32_t b) { return (void)a, (void)b, 0; }
int32_t WASI(environ_sizes_get)(int32_t many, int32_t size) {
  *(int32_t *)(intptr_t)many = 0;
  *(int32_t *)(intptr_t)size = 0;
  return 0;
}
int32_t WASI(clock_time_get)(int32_t a, int64_t b, int32_t out) {
  (void)a;
  (void)b;
  *(int64_t *)(intptr_t)out = 0;
  return 0;
}
int32_t WASI(fd_close)(int32_t a) { return (void)a, NOT_OPEN; }
int32_t WASI(fd_fdstat_get)(int32_t a, int32_t b) { return (void)a, (void)b, NOT_OPEN; }
int32_t WASI(fd_fdstat_set_flags)(int32_t a, int32_t b) { return (void)a, (void)b, NOT_OPEN; }
int32_t WASI(fd_prestat_get)(int32_t a, int32_t b) { return (void)a, (void)b, NOT_OPEN; }
int32_t WASI(fd_prestat_dir_name)(int32_t a, int32_t b, int32_t c) { return (void)a, (void)b, (void)c, NOT_OPEN; }
int32_t WASI(fd_read)(int32_t a, int32_t b, int32_t c, int32_t d) { return (void)a, (void)b, (void)c, (void)d, NOT_OPEN; }
int32_t WASI(fd_write)(int32_t a, int32_t b, int32_t c, int32_t d) { return (void)a, (void)b, (void)c, (void)d, NOT_OPEN; }
int32_t WASI(fd_seek)(int32_t a, int64_t b, int32_t c, int32_t d) { return (void)a, (void)b, (void)c, (void)d, NOT_OPEN; }
int32_t WASI(path_create_directory)(int32_t a, int32_t b, int32_t c) { return (void)a, (void)b, (void)c, NOT_OPEN; }
int32_t WASI(path_filestat_get)(int32_t a, int32_t b, int32_t c, int32_t d, int32_t e) { return (void)a, (void)b, (void)c, (void)d, (void)e, NOT_OPEN; }
int32_t WASI(path_open)(int32_t a, int32_t b, int32_t c, int32_t d, int32_t e, int64_t f, int64_t g, int32_t h, int32_t i) {
  return (void)a, (void)b, (void)c, (void)d, (void)e, (void)f, (void)g, (void)h, (void)i, NOT_OPEN;
}
int32_t WASI(path_remove_directory)(int32_t a, int32_t b, int32_t c) { return (void)a, (void)b, (void)c, NOT_OPEN; }
int32_t WASI(path_unlink_file)(int32_t a, int32_t b, int32_t c) { return (void)a, (void)b, (void)c, NOT_OPEN; }
_Noreturn void WASI(proc_exit)(int32_t code) {
  (void)code;
  __builtin_trap();
}
