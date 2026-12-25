// Tiny software rasteriser used for quick contact sheets while sculpting and animating.
// cc -O3 -march=native -ffast-math -shared -fPIC -fopenmp softrender.c -o softrender.so -lm
#include <math.h>
#include <stdlib.h>
#include <string.h>
typedef struct { int w, h, c; const unsigned char* d; } Tex;
static inline float mx(float a, float b) { return a > b ? a : b; }
static inline float mn(float a, float b) { return a < b ? a : b; }
static inline void sample(const Tex* t, float u, float v, float* o) {
  u -= floorf(u); v -= floorf(v);
  float x = u * t->w - .5f, y = v * t->h - .5f; int x0 = (int)floorf(x), y0 = (int)floorf(y); float fx = x - x0, fy = y - y0;
  for (int k = 0; k < 4; k++) o[k] = k == 3 ? 1.f : 0.f;
  float s[4] = {0, 0, 0, 0};
  for (int j = 0; j < 2; j++) for (int i = 0; i < 2; i++) {
    int xi = ((x0 + i) % t->w + t->w) % t->w, yi = ((y0 + j) % t->h + t->h) % t->h; float w = (i ? fx : 1 - fx) * (j ? fy : 1 - fy);
    const unsigned char* p = t->d + (yi * t->w + xi) * t->c; for (int k = 0; k < t->c; k++) s[k] += w * p[k];
  }
  for (int k = 0; k < t->c; k++) o[k] = s[k] / 255.f;
}
// P: clip-ready screen xyz (x,y pixels, z depth increasing away), n verts. Writes tri id + bary.
static void raster(const float* P, const int* T, int nt, int W, int H, float* zb, int* idb, float* bb, const float* uv, const int* mat, const Tex* tex, int cull, const float* wn, const float* lv) {
  for (int t = 0; t < nt; t++) {
    const float *a = P + 3 * T[3 * t], *b = P + 3 * T[3 * t + 1], *c = P + 3 * T[3 * t + 2];
    float ar = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if (fabsf(ar) < 1e-12f) continue;
    int two = mat && (mat[t] & 256);
    if (cull && !two && ar > 0) continue; // screen y down: front faces are ar<0
    int x0 = (int)mx(0, floorf(mn(a[0], mn(b[0], c[0])))), x1 = (int)mn(W - 1, ceilf(mx(a[0], mx(b[0], c[0]))));
    int y0 = (int)mx(0, floorf(mn(a[1], mn(b[1], c[1])))), y1 = (int)mn(H - 1, ceilf(mx(a[1], mx(b[1], c[1]))));
    if (a[2] <= 0 || b[2] <= 0 || c[2] <= 0) continue;
    int m = mat ? (mat[t] & 255) - 1 : -1;
    for (int y = y0; y <= y1; y++) for (int x = x0; x <= x1; x++) {
      float px = x + .5f, py = y + .5f;
      float w0 = ((b[0] - px) * (c[1] - py) - (b[1] - py) * (c[0] - px)) / ar, w1 = ((c[0] - px) * (a[1] - py) - (c[1] - py) * (a[0] - px)) / ar, w2 = 1 - w0 - w1;
      if (w0 < 0 || w1 < 0 || w2 < 0) continue;
      float z = 1.f / (w0 / a[2] + w1 / b[2] + w2 / c[2]);
      int i = y * W + x; if (z >= zb[i]) continue;
      float p0 = w0 * z / a[2], p1 = w1 * z / b[2], p2 = w2 * z / c[2];
      if (m >= 0 && tex[m].c == 4) { float o[4]; const float *ua = uv + 2 * T[3 * t], *ub = uv + 2 * T[3 * t + 1], *uc = uv + 2 * T[3 * t + 2];
        sample(&tex[m], p0 * ua[0] + p1 * ub[0] + p2 * uc[0], p0 * ua[1] + p1 * ub[1] + p2 * uc[1], o); if (o[3] < .4f) continue; }
      zb[i] = z; if (idb) { idb[i] = t; bb[3 * i] = p0; bb[3 * i + 1] = p1; bb[3 * i + 2] = p2; }
    }
  }
}
// V,N world; C linear rgb + spec (4 per vertex); cam: eye, right, up, fwd (12 floats), f (focal in px; negative = ortho scale px per metre)
void render(const float* V, const float* N, const float* C, const float* UV, int nv, const int* T, const int* mat, int nt, const Tex* tex, const float* cam, float f, int W, int H, const float* light, const float* bg, unsigned char* out) {
  float* P = malloc(sizeof(float) * 3 * nv);
  int S = 3072; float* SP = malloc(sizeof(float) * 3 * nv); float* sz = malloc(sizeof(float) * S * S);
  float L[3] = {light[0], light[1], light[2]}; float l = sqrtf(L[0] * L[0] + L[1] * L[1] + L[2] * L[2]); for (int k = 0; k < 3; k++) L[k] /= l;
  float r[3] = {L[2], 0, -L[0]}; l = sqrtf(r[0] * r[0] + r[2] * r[2]) + 1e-9f; r[0] /= l; r[2] /= l; float u[3] = {L[1] * r[2], L[2] * r[0] - L[0] * r[2], -L[1] * r[0]};
  float lo[3] = {1e9, 1e9, 1e9}, hi[3] = {-1e9, -1e9, -1e9};
  for (int i = 0; i < nv; i++) { const float* v = V + 3 * i; float s[3] = {v[0] * r[0] + v[1] * r[1] + v[2] * r[2], v[0] * u[0] + v[1] * u[1] + v[2] * u[2], -(v[0] * L[0] + v[1] * L[1] + v[2] * L[2])};
    for (int k = 0; k < 3; k++) { SP[3 * i + k] = s[k]; lo[k] = mn(lo[k], s[k]); hi[k] = mx(hi[k], s[k]); }
    float d[3] = {v[0] - cam[0], v[1] - cam[1], v[2] - cam[2]}; float x = d[0] * cam[3] + d[1] * cam[4] + d[2] * cam[5], y = d[0] * cam[6] + d[1] * cam[7] + d[2] * cam[8], z = d[0] * cam[9] + d[1] * cam[10] + d[2] * cam[11];
    if (f > 0) { P[3 * i] = W * .5f + f * x / z; P[3 * i + 1] = H * .5f - f * y / z; P[3 * i + 2] = z; } else { P[3 * i] = W * .5f - f * x; P[3 * i + 1] = H * .5f + f * y; P[3 * i + 2] = z + 1000; } }
  float ss = (S - 8) / mx(hi[0] - lo[0], hi[1] - lo[1]);
  for (int i = 0; i < nv; i++) { SP[3 * i] = (SP[3 * i] - lo[0]) * ss + 4; SP[3 * i + 1] = (SP[3 * i + 1] - lo[1]) * ss + 4; SP[3 * i + 2] = SP[3 * i + 2] - lo[2] + 1000; }
  for (int i = 0; i < S * S; i++) sz[i] = 1e9; raster(SP, T, nt, S, S, sz, 0, 0, UV, mat, tex, 0, 0, 0);
  float* zb = malloc(sizeof(float) * W * H); int* id = malloc(sizeof(int) * W * H); float* bb = malloc(sizeof(float) * 3 * W * H); float* nb = calloc(3 * W * H, sizeof(float)); float* pb = calloc(3 * W * H, sizeof(float));
  for (int i = 0; i < W * H; i++) { zb[i] = 1e9; id[i] = -1; }
  raster(P, T, nt, W, H, zb, id, bb, UV, mat, tex, 1, 0, 0);
  for (int i = 0; i < W * H; i++) if (id[i] >= 0) { const int* t = T + 3 * id[i]; float n[3] = {0, 0, 0}, p[3] = {0, 0, 0};
    for (int j = 0; j < 3; j++) for (int k = 0; k < 3; k++) { n[k] += bb[3 * i + j] * N[3 * t[j] + k]; p[k] += bb[3 * i + j] * V[3 * t[j] + k]; }
    float q = sqrtf(n[0] * n[0] + n[1] * n[1] + n[2] * n[2]) + 1e-9f; for (int k = 0; k < 3; k++) { nb[3 * i + k] = n[k] / q; pb[3 * i + k] = p[k]; } }
#pragma omp parallel for num_threads(2) schedule(dynamic, 8)
  for (int y = 0; y < H; y++) for (int x = 0; x < W; x++) { int i = y * W + x; float col[3] = {bg[0], bg[1], bg[2]};
    if (id[i] >= 0) { const int* t = T + 3 * id[i]; float *n = nb + 3 * i, *p = pb + 3 * i; float c[4] = {0, 0, 0, 0}; float uv[2] = {0, 0};
      for (int j = 0; j < 3; j++) { for (int k = 0; k < 4; k++) c[k] += bb[3 * i + j] * C[4 * t[j] + k]; if (UV) for (int k = 0; k < 2; k++) uv[k] += bb[3 * i + j] * UV[2 * t[j] + k]; }
      int m = mat ? (mat[id[i]] & 255) - 1 : -1; if (m >= 0) { float o[4]; sample(&tex[m], uv[0], uv[1], o); for (int k = 0; k < 3; k++) c[k] *= o[k] * o[k]; }
      float v[3]; if (f > 0) { for (int k = 0; k < 3; k++) v[k] = cam[k] - p[k]; } else for (int k = 0; k < 3; k++) v[k] = -cam[9 + k];
      float q = sqrtf(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]); for (int k = 0; k < 3; k++) v[k] /= q;
      float nv_ = n[0] * v[0] + n[1] * v[1] + n[2] * v[2]; float nn[3]; float sg = nv_ < 0 ? -1 : 1; for (int k = 0; k < 3; k++) nn[k] = n[k] * sg; nv_ = fabsf(nv_);
      float nl = nn[0] * L[0] + nn[1] * L[1] + nn[2] * L[2];
      float sx = ((p[0] + nn[0] * .003f) * r[0] + (p[1] + nn[1] * .003f) * r[1] + (p[2] + nn[2] * .003f) * r[2] - lo[0]) * ss + 4, sy = ((p[0] + nn[0] * .003f) * u[0] + (p[1] + nn[1] * .003f) * u[1] + (p[2] + nn[2] * .003f) * u[2] - lo[1]) * ss + 4, sd = -(p[0] * L[0] + p[1] * L[1] + p[2] * L[2]) - lo[2] + 1000;
      float sh = 0; for (int j = -2; j <= 2; j++) for (int k = -2; k <= 2; k++) { int X = (int)(sx + k * 3.f), Y = (int)(sy + j * 3.f); if (X < 0 || Y < 0 || X >= S || Y >= S || sz[Y * S + X] > sd - .006f) sh += 1; } sh /= 25;
      // ssao
      float occ = 0; int cnt = 0; float pr = f > 0 ? f / zb[i] : -f; unsigned hsh = (x * 73856093u) ^ (y * 19349663u);
      for (int a = 0; a < 20; a++) { float an = a * 2.399963f + (hsh % 628) * .01f, rr = sqrtf((a + .5f) / 20) * .055f * pr; int X = x + (int)(cosf(an) * rr), Y = y + (int)(sinf(an) * rr); if (X < 0 || Y < 0 || X >= W || Y >= H) continue; int j = Y * W + X; cnt++; if (id[j] < 0) continue;
        float d[3] = {pb[3 * j] - p[0], pb[3 * j + 1] - p[1], pb[3 * j + 2] - p[2]}; float dl = sqrtf(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) + 1e-6f; float dn = (d[0] * nn[0] + d[1] * nn[1] + d[2] * nn[2]) / dl; if (dn > .1f) occ += (dn - .1f) * (dl < .12f ? 1 : .0f) * 1.3f; }
      float ao = 1 - mn(.85f, cnt ? occ / cnt * 1.6f : 0);
      float w = .25f; float dif[3] = {mx(0, (nl + w * 1.0f) / (1 + w)), mx(0, (nl + w * .45f) / (1 + w * .45f)), mx(0, (nl + w * .3f) / (1 + w * .3f))}; if (c[3] < 0) { for (int k = 0; k < 3; k++) dif[k] = mx(0, nl); }
      float up = .5f + .5f * nn[1]; float h[3] = {L[0] + v[0], L[1] + v[1], L[2] + v[2]}; q = sqrtf(h[0] * h[0] + h[1] * h[1] + h[2] * h[2]); float nh = mx(0, (nn[0] * h[0] + nn[1] * h[1] + nn[2] * h[2]) / q);
      float sp = fabsf(c[3]); float gl = sp > 1.5f ? 400 : 28; float spec = powf(nh, gl) * (sp > 1.5f ? 2.5f : sp * .35f) * (sh * mx(0, nl > 0)); float fr = powf(1 - nv_, 4) * .12f * mn(1, sp) * ao;
      float shd = .15f + .85f * sh; float fl = mx(0, -nn[0] * L[0] * .8f + nn[2] * .35f + .15f);
      const float key[3] = {2.5f, 2.35f, 2.15f}, sky[3] = {.62f, .68f, .8f}, gr[3] = {.42f, .36f, .32f};
      for (int k = 0; k < 3; k++) col[k] = c[k] * (dif[k] * key[k] * (k ? sh : shd * .15f + sh * .85f) + ao * (sky[k] * up + gr[k] * (1 - up)) + fl * .35f * ao) * .62f + spec * 1.2f + fr;
    }
    for (int k = 0; k < 3; k++) { float q = col[k]; q *= .62f; q = q * (2.51f * q + .03f) / (q * (2.43f * q + .59f) + .14f); q = powf(mn(1, mx(0, q)), 1 / 2.2f); out[3 * i + k] = (unsigned char)(q * 255 + .5f); } }
  free(P); free(SP); free(sz); free(zb); free(id); free(bb); free(nb); free(pb);
}
// rasterise triangles in uv space: UV in pixels; writes tri id and barycentrics
void uvraster(const float* UV, const int* T, int nt, int W, int H, int* id, float* bb) {
  float* P = malloc(sizeof(float) * 9 * nt); int* I = malloc(sizeof(int) * 3 * nt); float* z = malloc(sizeof(float) * W * H); for (int i = 0; i < W * H; i++) { z[i] = 1e9; id[i] = -1; }
  for (int t = 0; t < nt; t++) for (int k = 0; k < 3; k++) { P[9 * t + 3 * k] = UV[2 * T[3 * t + k]]; P[9 * t + 3 * k + 1] = UV[2 * T[3 * t + k] + 1]; P[9 * t + 3 * k + 2] = 1; I[3 * t + k] = 3 * t + k; }
  raster(P, I, nt, W, H, z, id, bb, 0, 0, 0, 0, 0, 0); free(P); free(I); free(z);
}
