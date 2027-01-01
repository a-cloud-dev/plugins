#include <stddef.h>
#include <strings.h>

struct paper {
    const char *name;
    double width, height;
};

static const struct paper PAPERS[] = {
    {"a4", 595.276, 841.89}, {"letter", 612, 792}, {"a3", 841.89, 1190.551}, {"a5", 419.528, 595.276}, {"legal", 612, 1008}, {NULL, 0, 0},
};

int paperinit(void) { return 0; }
int paperdone(void) { return 0; }
const char *systempapername(void) { return "a4"; }
const char *defaultpapername(void) { return "a4"; }
const char *papername(const struct paper *paper) { return paper->name; }
double paperpswidth(const struct paper *paper) { return paper->width; }
double paperpsheight(const struct paper *paper) { return paper->height; }
const struct paper *paperfirst(void) { return PAPERS; }
const struct paper *papernext(const struct paper *paper) { return paper[1].name == NULL ? NULL : paper + 1; }

const struct paper *paperinfo(const char *name) {
    for (const struct paper *paper = PAPERS; paper->name != NULL; paper++)
        if (strcasecmp(paper->name, name) == 0) return paper;
    return NULL;
}

char *getpass(const char *prompt) { return (void)prompt, NULL; }
