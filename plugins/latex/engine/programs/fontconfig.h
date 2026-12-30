#pragma once

typedef unsigned char FcChar8;
typedef int FcBool;

#define FcFalse 0
#define FcTrue 1
#define FC_VERSION 21300
#define FC_FAMILY "family"
#define FC_STYLE "style"
#define FC_SLANT "slant"
#define FC_WEIGHT "weight"
#define FC_WIDTH "width"
#define FC_FILE "file"
#define FC_INDEX "index"
#define FC_FULLNAME "fullname"
#define FC_FONTFORMAT "fontformat"

typedef enum { FcResultMatch, FcResultNoMatch, FcResultTypeMismatch, FcResultNoId, FcResultOutOfMemory } FcResult;
typedef struct FcPattern FcPattern;
typedef struct FcConfig FcConfig;
typedef struct FcObjectSet FcObjectSet;
typedef struct {
    int nfont;
    int sfont;
    FcPattern **fonts;
} FcFontSet;

#ifdef __cplusplus
extern "C" {
#endif
FcBool FcInit(void);
int FcGetVersion(void);
FcConfig *FcConfigGetCurrent(void);
FcPattern *FcNameParse(const FcChar8 *name);
void FcPatternDestroy(FcPattern *pattern);
FcObjectSet *FcObjectSetBuild(const char *first, ...);
void FcObjectSetDestroy(FcObjectSet *objects);
FcFontSet *FcFontList(FcConfig *config, FcPattern *pattern, FcObjectSet *objects);
FcResult FcPatternGetString(const FcPattern *pattern, const char *object, int at, FcChar8 **value);
FcResult FcPatternGetInteger(const FcPattern *pattern, const char *object, int at, int *value);
#ifdef __cplusplus
}
#endif
