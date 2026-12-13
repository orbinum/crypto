"""Constantes de ronda de Poseidon con el Grain LFSR de la especificación
(Grassi et al., Poseidon, apéndice F; script de referencia generate_params_poseidon.sage).

Uso: python grain.py t R_F R_P  -> imprime las constantes, una ronda por línea, en hex.
"""
import sys

P = 2**31 - 2**24 + 1  # KoalaBear
N = 31                  # bits del campo


def bits(value, width):
    return [(value >> (width - 1 - i)) & 1 for i in range(width)]


class Grain:
    def __init__(self, field_type, sbox, n, t, rf, rp):
        state = bits(field_type, 2) + bits(sbox, 4) + bits(n, 12) + bits(t, 12) + bits(rf, 10) + bits(rp, 10) + [1] * 30
        assert len(state) == 80
        self.s = state
        for _ in range(160):
            self._step()

    def _step(self):
        s = self.s
        new = s[62] ^ s[51] ^ s[38] ^ s[23] ^ s[13] ^ s[0]
        self.s = s[1:] + [new]
        return new

    def bit(self):
        # Self-shrinking: de cada par, si el primero es 1 se emite el segundo.
        while True:
            a = self._step()
            b = self._step()
            if a == 1:
                return b

    def field_element(self):
        while True:
            v = 0
            for _ in range(N):
                v = (v << 1) | self.bit()
            if v < P:
                return v


def constants(t, rf, rp):
    g = Grain(1, 0, N, t, rf, rp)
    return [[g.field_element() for _ in range(t)] for _ in range(rf + rp)]


if __name__ == "__main__":
    t, rf, rp = map(int, sys.argv[1:4])
    for row in constants(t, rf, rp):
        print(" ".join("0x%08x" % v for v in row))
