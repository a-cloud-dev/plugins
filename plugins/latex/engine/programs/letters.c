#include <stdio.h>
#include <stdlib.h>
#include <unicode/udata.h>

__attribute__((constructor)) static void letters(void) {
    FILE *file = fopen("/t/cnf/icudt68l.dat", "rb");
    if (file == NULL) return;
    fseek(file, 0, SEEK_END);
    long size = ftell(file);
    rewind(file);
    void *data = aligned_alloc(16, (size + 15) & ~15L);
    if (data != NULL && fread(data, 1, size, file) == (size_t)size) {
        UErrorCode error = U_ZERO_ERROR;
        udata_setCommonData(data, &error);
    }
    fclose(file);
}
