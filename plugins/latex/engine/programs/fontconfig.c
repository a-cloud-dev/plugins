#include "fontconfig.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define LIST "/t/cnf/fonts.list"

struct FcPattern {
    char *names[4];
    int numbers[4];
};
struct FcConfig {
    int unused;
};
struct FcObjectSet {
    int unused;
};

static const char *const TEXTS[] = {FC_FILE, FC_FAMILY, FC_STYLE, FC_FULLNAME};
static const char *const NUMBERS[] = {FC_INDEX, FC_WEIGHT, FC_WIDTH, FC_SLANT};
static struct FcConfig config;
static struct FcPattern asked;
static struct FcObjectSet objects;
static FcFontSet found;

static char *cut(char **rest) {
    char *part = strsep(rest, "\t");
    return part == NULL ? "" : part;
}

static struct FcPattern *listed(char *line) {
    struct FcPattern *font = calloc(1, sizeof *font);
    if (font == NULL) return NULL;
    for (int at = 0; at < 4; at++) font->numbers[at] = atoi(cut(&line));
    for (int at = 0; at < 4; at++) font->names[at] = strdup(cut(&line));
    return font;
}

FcFontSet *FcFontList(FcConfig *from, FcPattern *pattern, FcObjectSet *wanted) {
    (void)from, (void)pattern, (void)wanted;
    if (found.nfont > 0) return &found;
    FILE *file = fopen(LIST, "r");
    if (file == NULL) return &found;
    char *line = NULL;
    size_t room = 0;
    while (getline(&line, &room, file) > 0) {
        line[strcspn(line, "\n")] = '\0';
        if (found.nfont == found.sfont) {
            found.sfont = found.sfont == 0 ? 256 : found.sfont * 2;
            found.fonts = realloc(found.fonts, sizeof *found.fonts * found.sfont);
        }
        found.fonts[found.nfont++] = listed(line);
    }
    free(line);
    fclose(file);
    return &found;
}

static char *piece(char *names, int at) {
    static char *kept[4096];
    static int count;
    for (; at > 0 && names != NULL; at--) {
        names = strchr(names, '|');
        if (names != NULL) names++;
    }
    if (names == NULL || *names == '\0') return NULL;
    if (strchr(names, '|') == NULL) return names;
    char *copy = strndup(names, strcspn(names, "|"));
    free(kept[count]);
    kept[count] = copy;
    count = (count + 1) % 4096;
    return copy;
}

FcResult FcPatternGetString(const FcPattern *font, const char *object, int at, FcChar8 **value) {
    for (int kind = 0; kind < 4; kind++) {
        if (strcmp(object, TEXTS[kind]) != 0) continue;
        *value = (FcChar8 *)piece(font->names[kind], at);
        return *value == NULL ? FcResultNoMatch : FcResultMatch;
    }
    return FcResultNoMatch;
}

FcResult FcPatternGetInteger(const FcPattern *font, const char *object, int at, int *value) {
    for (int kind = 0; kind < 4 && at == 0; kind++) {
        if (strcmp(object, NUMBERS[kind]) != 0) continue;
        *value = font->numbers[kind];
        return FcResultMatch;
    }
    return FcResultNoMatch;
}

FcBool FcInit(void) { return FcTrue; }
int FcGetVersion(void) { return FC_VERSION; }
FcConfig *FcConfigGetCurrent(void) { return &config; }
FcPattern *FcNameParse(const FcChar8 *name) { return (void)name, &asked; }
void FcPatternDestroy(FcPattern *pattern) { (void)pattern; }
FcObjectSet *FcObjectSetBuild(const char *first, ...) { return (void)first, &objects; }
void FcObjectSetDestroy(FcObjectSet *set) { (void)set; }
