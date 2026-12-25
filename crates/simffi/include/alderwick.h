/* Alderwick's simulation, C interface. Contract: docs/ARCHITECTURE.md. JSON examples: docs/API.md.
   All text is UTF-8 JSON. Text returned by aw_text stays valid until the next call on the same handle.
   A handle may be used from one thread at a time. */
#ifndef ALDERWICK_H
#define ALDERWICK_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

typedef struct AwSim AwSim;

uint32_t aw_version(void);
uint8_t *aw_alloc(uint32_t n);
void aw_free(uint8_t *p, uint32_t n);

/* bundle: {"path": content of data/path, ..., "world": start world object, or its path as a string} */
AwSim *aw_new(const uint8_t *bundle, uint32_t len, uint64_t seed);
AwSim *aw_load(const uint8_t *bundle, uint32_t len, const uint8_t *save, uint32_t save_len);
int32_t aw_ok(AwSim *h); /* 0: starting failed, aw_text says why */
void aw_drop(AwSim *h);

void aw_step(AwSim *h, uint32_t ticks);

const uint8_t *aw_text(AwSim *h, uint32_t *out_len_or_null);
uint32_t aw_text_len(AwSim *h);

/* All return 0 when fine and leave their answer in aw_text; -1 with {"error": "..."}; -2 on a dead handle. */
int32_t aw_command(AwSim *h, const uint8_t *json, uint32_t len);
int32_t aw_query(AwSim *h, const uint8_t *json, uint32_t len);
int32_t aw_snapshot(AwSim *h);
int32_t aw_events(AwSim *h);
int32_t aw_save(AwSim *h);
uint64_t aw_hash(AwSim *h);

#ifdef __cplusplus
}
#endif
#endif
