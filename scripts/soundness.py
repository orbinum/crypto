#!/usr/bin/env python3
"""Independent recalculation of the proven round-by-round soundness of Orbinum's STARK proofs.

The production number comes from Plonky3's p3-security crate. This script shares no code with it.
The round structure follows Block et al. (ePrint 2023/1071, 2024/1553); the Johnson-regime line
count is DKT26's closed bound as ArkLib formalises it (github.com/Verified-zkEVM/ArkLib); every
term is cross-checked against Ethereum Foundation's soundcalc (github.com/ethereum/soundcalc).
The AIR table below is pinned to the code by the test the_recalculation_describes_every_air.

Protocol (Plonky3 uni-stark, HidingFriPcs, zero-knowledge)
    KoalaBear p = 2^31 - 2^24 + 1, challenges in K = F_p^5, |K| = p^5.
    FRI: rate rho = 2^-5, 52 queries, fold arity up to 4 (largest arities first), final polynomial
    of 2^4 coefficients. Grinding: 8 bits per commit round, 16 bits before the query phase, 16 bits
    before the batching challenge and 16 bits before the out-of-domain point. Grinding of b bits adds
    b bits to the round it precedes and only to that round.
    ALI combines constraints with powers of one challenge; DEEP opens at zeta and zeta*g
    (max_combo = 2); max constraint degree 4. Every opened codeword (trace columns, quotient chunks,
    random codewords) is batched with powers of one challenge into one FRI instance of N codewords.
    ZK doubles the committed trace, so k = 2^(log_rows + 1) and n = k / rho.
    Merkle trees use SHA3-384 (collision resistance 192 bits), which caps every result at 192.

Round errors (each is a count of bad challenges divided by |K|, times 2^-grinding)
    L is the list size: 1 in the unique-decoding regime (UDR) and L+ = (m + 1/2) / sqrt(rho) in the
    list-decoding regime (LDR) at agreement alpha = (1 + 1/(2m)) sqrt(rho)  [BCHKS25 Thm 4.2].
    Proximity parameter delta: (1 - rho) / 2 in UDR, 1 - alpha in LDR.

    ALI       L * C / |K|, C constraints: a nonzero constraint combination is a polynomial of degree
              C - 1 in the challenge, for each of the L candidate traces  [ePrint 2024/1553; Ha22 Thm 8;
              soundcalc charges C, which is kept here].
    DEEP      L * (d (k + c - 1) + (k - 1)) / (|K| - k - n), d = 4, c = max_combo = 2
              [ePrint 2024/1553; Ha22 (ePrint 2022/1216) Thm 8, as encoded in soundcalc].
    batching  mutual correlated agreement over a curve of degree l = N - 1 on RS[n, k].
    fold i    mutual correlated agreement over a curve of degree l = a_i - 1 on the folded code
              RS[n / A_i, k / A_i], A_i the product of the arities up to round i.
    query     (1 - delta)^q.

    Exceptional counts for a curve of degree l on RS[n, k]  (count / |K| is the round error):
      UDR   BCHKS25 Cor 1.4:            l * (delta n + 1)               (as read through soundcalc)
            BCIKS20 Thm 1.5 / 6.2:      l * n
      LDR   DKT26 Thm 5.12, App B.1-B.2: l * (8/3) n t^3 / rho_minus,   t = m + 1/2, rho_minus = (k-1)/n
            BCIKS20 Thm 1.5 / 6.2:      l * t^7 n^2 / (3 rho^(3/2))
      DKT26 states the line count (8/3) n t^3 / rho_minus at agreement sqrt(rho_minus) + eta with
      m = max(ceil(sqrt(rho_minus) / (2 eta)), 3); a degree-l curve is charged l line counts at
      height h + 1, which obey the same closed bound. Using rho_minus < rho only makes it larger.

    Proven bits = min(192, max over regimes of min over rounds), with m searched over 3..1000 in LDR.

Run: python3 scripts/soundness.py
    Exits 1 if any AIR's result is below 132 bits or differs from the production figure.
"""
import math
import sys

P = 2**31 - 2**24 + 1
LOG_K_EXACT = 5 * math.log2(P)
LOG_RHO = 5
RHO = 2.0**-LOG_RHO
NUM_QUERIES = 52
MAX_LOG_ARITY = 2
LOG_FINAL_POLY_LEN = 4
GRIND_COMMIT, GRIND_QUERY, GRIND_BATCH, GRIND_DEEP = 8, 16, 16, 16
MAX_DEGREE, MAX_COMBO = 4, 2
HASH_CAP = 192
TARGET = 132
M_MAX = 1000

# name, log_rows (witness), constraints, batched codewords, production proven bits (UDR, LDR)
AIRS = [
    ("unshield", 7, 542, 528, (65, 135)),
    ("call", 7, 589, 528, (65, 135)),
    ("transfer 2->2", 7, 585, 554, (65, 135)),
    ("transfer 4->4", 8, 661, 562, (65, 134)),
    ("transfer 8->8", 9, 809, 570, (65, 134)),
]


def fold_arities(log_k):
    total, arities = log_k - LOG_FINAL_POLY_LEN, []
    while total > 0:
        step = min(MAX_LOG_ARITY, total)
        arities.append(2**step)
        total -= step
    return arities


def curve_count(n, k, ell, m, bound):
    """Exceptional challenges for a degree-ell curve on RS[n, k]; m is None in UDR."""
    rho = k / n
    if m is None:
        return ell * ((1 - rho) / 2 * n + 1) if bound == "DKT26" else ell * n
    t = m + 0.5
    if bound == "DKT26":
        return ell * (8 / 3) * n * t**3 / ((k - 1) / n)
    return ell * t**7 * n**2 / (3 * rho**1.5)


def round_bits(log_rows, constraints, batched, m, bound, log_k_field):
    """Bits of every round, as (name, bits) pairs."""
    k = 2 ** (log_rows + 1)
    n = k << LOG_RHO
    if m is None:
        list_size, delta = 1.0, (1 - RHO) / 2
    else:
        list_size, delta = (m + 0.5) / math.sqrt(RHO), 1 - (1 + 1 / (2 * m)) * math.sqrt(RHO)
    field = 2.0**log_k_field

    def bits(count, grind=0):
        return log_k_field - math.log2(count) + grind

    deep = MAX_DEGREE * (k + MAX_COMBO - 1) + (k - 1)
    rows = [
        ("ALI", bits(list_size * constraints)),
        ("DEEP", -math.log2(list_size * deep / (field - k - n)) + GRIND_DEEP),
        ("batching", bits(curve_count(n, k, batched - 1, m, bound), GRIND_BATCH)),
    ]
    acc = 1
    for i, a in enumerate(fold_arities(log_rows + 1)):
        acc *= a
        rows.append((f"fold {i + 1} (x{a})", bits(curve_count(n // acc, k // acc, a - 1, m, bound), GRIND_COMMIT)))
    rows.append(("query", -NUM_QUERIES * math.log2(1 - delta) + GRIND_QUERY))
    return rows


def best_ldr(log_rows, constraints, batched, bound, log_k_field):
    best = None
    for m in range(3, M_MAX + 1):
        rows = round_bits(log_rows, constraints, batched, m, bound, log_k_field)
        value = min(b for _, b in rows)
        if best is None or value > best[0]:
            best = (value, m, rows)
    return best


def proven(log_rows, constraints, batched, bound, log_k_field):
    udr = min(b for _, b in round_bits(log_rows, constraints, batched, None, bound, log_k_field))
    ldr, m, _ = best_ldr(log_rows, constraints, batched, bound, log_k_field)
    return min(udr, HASH_CAP), min(ldr, HASH_CAP), m


def print_air(name, log_rows, constraints, batched, prod):
    print(f"\n== {name}: log_rows {log_rows} (k = 2^{log_rows + 1}, n = 2^{log_rows + 1 + LOG_RHO}), "
          f"C = {constraints}, N = {batched}, folds {fold_arities(log_rows + 1)}")
    udr = {b: round_bits(log_rows, constraints, batched, None, b, LOG_K_EXACT) for b in ("DKT26", "BCIKS20")}
    ldr = {b: best_ldr(log_rows, constraints, batched, b, LOG_K_EXACT) for b in ("DKT26", "BCIKS20")}
    print(f"   {'round':<14}{'UDR':>9}{'UDR/BCIKS':>11}{'LDR m=' + str(ldr['DKT26'][1]):>12}"
          f"{'BCIKS m=' + str(ldr['BCIKS20'][1]):>13}")
    for i, (label, _) in enumerate(udr["DKT26"]):
        cells = [udr["DKT26"][i][1], udr["BCIKS20"][i][1], ldr["DKT26"][2][i][1], ldr["BCIKS20"][2][i][1]]
        print(f"   {label:<14}" + "".join(f"{c:>{w}.2f}" for c, w in zip(cells, (9, 11, 12, 13))))
    for column, rows in (("UDR", udr["DKT26"]), ("UDR/BCIKS", udr["BCIKS20"]),
                         ("LDR", ldr["DKT26"][2]), ("LDR/BCIKS", ldr["BCIKS20"][2])):
        label, value = min(rows, key=lambda r: r[1])
        print(f"   binding {column:<10} {label:<14} {value:7.2f}")
    results = {}
    for log_k_field, tag in ((LOG_K_EXACT, "exact |K|"), (155.0, "|K| = 2^155")):
        u, l, m = proven(log_rows, constraints, batched, "DKT26", log_k_field)
        ub, lb, mb = proven(log_rows, constraints, batched, "BCIKS20", log_k_field)
        results[tag] = (u, l)
        print(f"   {tag:<12} DKT26: UDR {math.floor(u)} / LDR {math.floor(l)} (m={m}) -> {math.floor(max(u, l))}"
              f"   BCIKS20: UDR {math.floor(ub)} / LDR {math.floor(lb)} (m={mb}) -> {math.floor(max(ub, lb))}")
    print(f"   production   UDR {prod[0]} / LDR {prod[1]}")
    return math.floor(max(results["exact |K|"])), prod[1]


def main():
    print(f"log2|K| exact = {LOG_K_EXACT:.4f} (production rounds to 155); rho = 2^-{LOG_RHO}, "
          f"{NUM_QUERIES} queries, hash cap {HASH_CAP}")
    print("columns: bits per round; UDR and LDR use BCHKS25 / DKT26, the BCIKS columns BCIKS20")
    results = [print_air(name, lr, c, nb, prod) for name, lr, c, nb, prod in AIRS]
    worst = min(mine for mine, _ in results)
    agree = all(mine == production for mine, production in results)
    print(f"\nminimum proven bits (DKT26, exact |K|): {worst}; target {TARGET}; "
          f"{'agrees' if agree else 'DISAGREES'} with production")
    return 0 if worst >= TARGET and agree else 1


if __name__ == "__main__":
    sys.exit(main())
