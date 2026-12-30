#include "intsimdmatrix.h"
#ifdef __wasm_simd128__
#include <wasm_simd128.h>
namespace tesseract {
static inline v128_t more(v128_t sum, v128_t u, const int8_t *w) {
  const v128_t v = wasm_v128_load(w);
  return wasm_i32x4_add(sum, wasm_i32x4_extadd_pairwise_i16x8(wasm_i16x8_add(wasm_i16x8_extmul_low_i8x16(u, v), wasm_i16x8_extmul_high_i8x16(u, v))));
}
static inline v128_t sums(v128_t a, v128_t b, v128_t c, v128_t d) {
  const v128_t ab = wasm_i32x4_add(wasm_i32x4_shuffle(a, b, 0, 4, 2, 6), wasm_i32x4_shuffle(a, b, 1, 5, 3, 7));
  const v128_t cd = wasm_i32x4_add(wasm_i32x4_shuffle(c, d, 0, 4, 2, 6), wasm_i32x4_shuffle(c, d, 1, 5, 3, 7));
  return wasm_i32x4_add(wasm_i64x2_shuffle(ab, cd, 0, 2), wasm_i64x2_shuffle(ab, cd, 1, 3));
}
static void four(int dim2, const int8_t *w, const TFloat *scales, const int8_t *u, TFloat *out) {
  const int n = dim2 - 1;
  const int8_t *r0 = w, *r1 = w + dim2, *r2 = r1 + dim2, *r3 = r2 + dim2;
  v128_t s0 = wasm_i32x4_const_splat(0), s1 = s0, s2 = s0, s3 = s0;
  int at = 0;
  for (; at + 16 <= n; at += 16) {
    const v128_t v = wasm_v128_load(u + at);
    s0 = more(s0, v, r0 + at); s1 = more(s1, v, r1 + at); s2 = more(s2, v, r2 + at); s3 = more(s3, v, r3 + at);
  }
  int rest[4] = {r0[n] * INT8_MAX, r1[n] * INT8_MAX, r2[n] * INT8_MAX, r3[n] * INT8_MAX};
  for (; at < n; ++at) { rest[0] += u[at] * r0[at]; rest[1] += u[at] * r1[at]; rest[2] += u[at] * r2[at]; rest[3] += u[at] * r3[at]; }
  const v128_t all = wasm_i32x4_add(sums(s0, s1, s2, s3), wasm_v128_load(rest));
  wasm_v128_store(out, wasm_f32x4_mul(wasm_f32x4_convert_i32x4(all), wasm_v128_load(scales)));
}
static void rows(int dim1, int dim2, const int8_t *w, const TFloat *scales, const int8_t *u, TFloat *out) {
  int row = 0;
  for (; row + 4 <= dim1; row += 4) four(dim2, w + row * dim2, scales + row, u, out + row);
  for (; row < dim1; ++row) {
    const int8_t *r = w + row * dim2;
    int total = r[dim2 - 1] * INT8_MAX;
    for (int at = 0; at < dim2 - 1; ++at) total += u[at] * r[at];
    out[row] = total * scales[row];
  }
}
static const IntSimdMatrix quick = {rows, 1, 1, 1, 1};
void hurry() { IntSimdMatrix::intSimdMatrix = &quick; }
}
#else
namespace tesseract {
void hurry() {}
}
#endif
