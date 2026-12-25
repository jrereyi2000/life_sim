"""Sparse surface nets on an SDF, symmetric in x."""
import numpy as np
def surface_nets(f, lo, hi, h, sym=True):
    """f(P)->d. Returns V, quads->tris of {f<0} boundary. If sym, only the x>=0 half (vertices on x=0 exact)."""
    lo = np.array(lo, float); hi = np.array(hi, float)
    if sym: lo[0] = -h / 2 - h
    n = np.ceil((hi - lo) / h).astype(int) + 1; B = 8; nb = -(-n // B); n = nb * B
    c = np.stack(np.meshgrid(*[np.arange(k) for k in nb], indexing='ij'), -1).reshape(-1, 3)
    ctr = lo + (c * B + (B - 1) / 2) * h; d = f(ctr); keep = np.abs(d) < B * h * 1.15 + .012
    G = np.full(tuple(n), 1.0, np.float32)
    D3 = np.where(d < 0, -1., 1.).reshape(nb); G[:] = np.repeat(np.repeat(np.repeat(D3, B, 0), B, 1), B, 2)
    off = np.stack(np.meshgrid(*[np.arange(B)] * 3, indexing='ij'), -1).reshape(-1, 3); ck = c[keep]
    for s in range(0, len(ck), 256):
        q = (ck[s:s + 256, None] * B + off[None]).reshape(-1, 3); G[q[:, 0], q[:, 1], q[:, 2]] = f(lo + q * h)
    S = G < 0; cnt = np.zeros(tuple(n - 1), np.int8); C8 = [(i, j, k) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    sl = lambda A, o: A[o[0]:A.shape[0] - 1 + o[0], o[1]:A.shape[1] - 1 + o[1], o[2]:A.shape[2] - 1 + o[2]]
    for o in C8: cnt += sl(S, o)
    cells = np.argwhere((cnt > 0) & (cnt < 8)); vid = np.full(cnt.shape, -1, np.int32); vid[tuple(cells.T)] = np.arange(len(cells))
    acc = np.zeros((len(cells), 3)); m = np.zeros(len(cells))
    for a in range(3):
        for o in C8:
            if o[a]: continue
            o2 = list(o); o2[a] = 1; g0 = sl(G, o)[tuple(cells.T)]; g1 = sl(G, o2)[tuple(cells.T)]; w = (g0 < 0) != (g1 < 0)
            t = g0 / np.where(w, g0 - g1, 1); p = np.tile(np.array(o, float), (len(cells), 1)); p[:, a] = t; acc += p * w[:, None]; m += w
    V = lo + (cells + acc / m[:, None]) * h; Q = []
    for a in range(3):
        b, c_ = (a + 1) % 3, (a + 2) % 3; s0 = [slice(None)] * 3; s1 = [slice(None)] * 3; s0[a] = slice(0, -1); s1[a] = slice(1, None)
        e = np.argwhere(S[tuple(s0)] != S[tuple(s1)]); e = e[(e[:, b] > 0) & (e[:, c_] > 0) & (e[:, b] < S.shape[b] - 1) & (e[:, c_] < S.shape[c_] - 1)]
        ins = S[tuple(e.T)]; r = []
        for db, dc in ((0, 0), (-1, 0), (-1, -1), (0, -1)): k = e.copy(); k[:, b] += db; k[:, c_] += dc; r.append(vid[tuple(k.T)])
        r = np.stack(r, 1); r[~ins] = r[~ins][:, ::-1]; Q.append(r)
    Q = np.concatenate(Q); Q = Q[(Q >= 0).all(1)]
    if sym:
        V[np.abs(V[:, 0]) < h * .5, 0] = 0; Q = Q[(V[Q, 0] >= 0).all(1) & (V[Q, 0] > 0).any(1)]
    u, inv = np.unique(Q, return_inverse=True); Q = inv.reshape(-1, 4); V = V[u]
    return V, np.concatenate([Q[:, [0, 1, 2]], Q[:, [0, 2, 3]]])
