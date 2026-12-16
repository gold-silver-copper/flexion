"""Adversarial tests for noisy.py (stdlib unittest only).

Every numeric expectation is derived by hand from the generative story in the
noisy.py docstring or by an independent brute-force enumeration over validity
bits, regimes and systematic forms. No empirical or performance locks.
"""
from itertools import product
import math
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from noisy import Model, MAX_LINEAGES  # noqa: E402


def row(x, *cells):
    return (x, [[x], *[list(c) for c in cells]])


# Scenario A: one class, slot1 = stem+u, slot2 = stem+un. Query "mila".
TRAIN_A = [row('kata', ['katu'], ['katun'], ['katus'], ['katao'], ['katae'], ['kataa'])]
KNOWN_A = [(1, ('milu',))]
# Variants: slot1 {u, y}, slot2 {un, yn}.
TRAIN_V = [row('kata', ['katu', 'katy'], ['katun', 'katyn'], ['katus'], ['katao'],
               ['katae'], ['kataa'])]
KNOWN_V = [(1, ('milu', 'mily'))]


# Scenario B (as in worlds.teach): majority u (3), minority i (2). Query "dar".
def teach():
    for x, minority in [('pelor', False), ('gerol', False), ('sunar', False),
                        ('tamik', True), ('nalus', True)]:
        e = 'i' if minority else 'u'
        yield row(x, [x + e], [x + e + 'n'], [x + e + 's'], [x + 'o'], [x + 'e'], [x + 'a'])


TRAIN_B = list(teach())
KNOWN_B = [(3, ('daru',)), (2, ('dari',))]


def brute_validity(known, menu, obs, alpha=1.0, eta=0.5, lam=0.5, sigma=0.25):
    """P(z_j = 1 | reports) by explicit enumeration of the docstring story.

    obs: distinct lineages as (spelling, badge), in sorted-ID order.
    """
    hyps = [(float(n), tuple(V)) for n, V in known]
    hyps += [(alpha * (1 - eta) / len(menu), (f,)) for f in menu]
    hyps.append((alpha * eta, ()))
    support = {m: float(sum(n for n, V in known if m in V)) for m in menu}
    k = len(obs)
    total, valid = 0.0, [0.0] * k
    for prior, V in hyps:
        W = [m for m in menu if m not in V]
        gw = sum(support[m] for m in W)

        def C(w, W=W, gw=gw):
            if w not in W:
                return 0.0
            u = 1.0 / len(W)
            g = support[w] / gw if gw > 0 else u
            return lam * g + (1 - lam) * u

        systematic = [(w, C(w)) for w in W] + ([(None, 1.0)] if not W else [])
        for z in product((0, 1), repeat=k):
            pz = 1.0
            for zj, (o, p) in zip(z, obs):
                pz *= p if zj else 1 - p
                if zj:
                    pz *= (1.0 / len(V)) if o in V else 0.0
            corrupt = [o for zj, (o, _) in zip(z, obs) if not zj]
            ind = math.prod(C(o) for o in corrupt)
            sysm = sum(c * all(o == w for o in corrupt) for w, c in systematic)
            lik = prior * pz * ((1 - sigma) * ind + sigma * sysm)
            total += lik
            for j in range(k):
                if z[j]:
                    valid[j] += lik
    return [v / total for v in valid]


class Base(unittest.TestCase):
    def close(self, a, b, tol=1e-9):
        self.assertTrue(abs(a - b) <= tol * max(1.0, abs(a), abs(b)), f'{a} != {b}')

    def same(self, out1, out2, tol=1e-9):
        d1, v1, r1 = out1
        d2, v2, r2 = out2
        self.assertEqual(set(v1), set(v2))
        for k in v1:
            self.close(v1[k], v2[k], tol)
        for y in set(d1) | set(d2):
            self.close(d1.get(y, 0.0), d2.get(y, 0.0), tol)
        self.close(r1, r2, tol)


class HandDerived(Base):
    MENU = ['milo', 'milu']

    def test_tiny_binary_menu_exact(self):
        # Weights: K 1*.75, N(milu) .25*.75, N(milo) .25*.25*C=1, OFF .5*.25*.75.
        for sigma in (0.0, 0.25, 1.0):  # one lineage: sigma cannot matter
            dist, val, res = Model(TRAIN_A, sigma=sigma).infer(
                'mila', 1, 2, [('milu', 0.75, 'r1')], self.MENU)
            self.close(val['r1'], 6 / 7)
            self.close(dist['milun'], 57 / 70)
            self.close(dist['milon'], 1 / 35)
            self.close(res, 11 / 70)
            self.assertEqual(set(dist), {'milun', 'milon'})

    def test_missing_report_is_prior_predictive(self):
        dist, val, res = Model(TRAIN_A).infer('mila', 1, 2, [], self.MENU)
        self.assertEqual(val, {})
        self.close(dist['milun'], 0.6875)
        self.close(dist['milon'], 0.0625)
        self.close(res, 0.25)

    def test_degeneracy_trust_all(self):
        dist, val, res = Model(TRAIN_A).infer(
            'mila', 1, 2, [('milu', 1 - 1e-12, 'r1')], self.MENU)
        self.close(dist['milun'], 0.9, 1e-9)
        self.close(dist.get('milon', 0.0), 0.0, 1e-9)
        self.close(res, 0.1, 1e-9)
        self.close(val['r1'], 1.0, 1e-9)

    def test_degeneracy_badge_zero_is_not_ignore(self):
        # Trap: "low badge = ignore" is impossible under the story, because a
        # corrupt lineage never emits a valid form. Badge -> 0 refutes V_h ∋ o.
        dist, val, res = Model(TRAIN_A).infer(
            'mila', 1, 2, [('milu', 1e-12, 'r1')], self.MENU)
        self.close(dist['milun'], 0.3, 1e-9)
        self.close(dist['milon'], 0.2, 1e-9)
        self.close(res, 0.5, 1e-9)
        ignore = Model(TRAIN_A).infer('mila', 1, 2, [], self.MENU)
        self.assertGreater(abs(ignore[0]['milun'] - dist['milun']), 0.3)


class BruteForce(Base):
    CASES = [
        (TRAIN_A, KNOWN_A, ['milo', 'milu'], [('milu', 0.75)]),
        (TRAIN_A, KNOWN_A, ['milo', 'milu'], [('milo', 0.75), ('milu', 0.25)]),
        (TRAIN_A, KNOWN_A, ['milo', 'milu', 'mily'], [('milo', 0.75), ('milo', 0.6)]),
        (TRAIN_A, KNOWN_A, ['milo', 'milu', 'mily'],
         [('milo', 0.75), ('mily', 0.3), ('milo', 0.9)]),
        (TRAIN_V, KNOWN_V, ['milo', 'milu', 'mily'], [('mily', 0.75)]),
        (TRAIN_V, KNOWN_V, ['milo', 'milu', 'mily'], [('milu', 0.75), ('mily', 0.75)]),
        (TRAIN_V, KNOWN_V, ['milu', 'mily'], [('milu', 0.4), ('mily', 0.25)]),  # W_K empty
        (TRAIN_B, KNOWN_B, ['dari', 'daro', 'daru'], [('dari', 0.75)]),
        (TRAIN_B, KNOWN_B, ['dari', 'daro', 'daru'], [('daro', 0.75)]),
        (TRAIN_B, KNOWN_B, ['dari', 'daro', 'daru'],
         [('dari', 0.25), ('dari', 0.75), ('daro', 0.5)]),
    ]
    CALL = {id(TRAIN_A): 'mila', id(TRAIN_V): 'mila', id(TRAIN_B): 'dar'}

    def test_validity_matches_enumeration(self):
        for train, known, menu, obs in self.CASES:
            for sigma in (0.0, 0.25, 1.0):
                for lam in (0.0, 0.5, 0.9):
                    ids = [f'r{j}' for j in range(len(obs))]
                    reps = [(o, p, i) for (o, p), i in zip(obs, ids)]
                    _, val, _ = Model(train, sigma=sigma, lam=lam).infer(
                        self.CALL[id(train)], 1, 2, reps, menu)
                    want = brute_validity(known, menu, obs, lam=lam, sigma=sigma)
                    with self.subTest(menu=menu, obs=obs, sigma=sigma, lam=lam):
                        for i, w in zip(ids, want):
                            self.close(val[i], w)


class Invariants(Base):
    def test_target_mass_plus_residual_is_one(self):
        calls = [
            (TRAIN_A, 'mila', ['milo', 'milu', 'mily'], [('milo', 0.75, 'a'), ('mily', 0.1, 'b')]),
            (TRAIN_A, 'mila', ['milo', 'milu'], []),
            (TRAIN_A, 'zzz', ['milo', 'milu'], [('milo', 0.5, 'a')]),  # no class match
            (TRAIN_V, 'mila', ['milu', 'mily'], [('milu', 0.9, 'a')]),
            (TRAIN_B, 'dar', ['dari', 'daro', 'daru'],
             [('dari', 0.25, 'a'), ('daro', 0.75, 'b'), ('daru', 0.5, 'c')]),
        ]
        for beta in (0.0, 1.0, 5.0):
            for sigma in (0.0, 0.5, 1.0):
                for train, x, menu, reps in calls:
                    for s, t in ((1, 2), (2, 1), (1, 6)):
                        model = Model(train, beta=beta, sigma=sigma)
                        if train is TRAIN_B and sigma == 1:
                            # All known and novel source classes here are singletons.
                            with self.assertRaisesRegex(ValueError, 'impossible reports'):
                                model.infer(x, s, t, reps, menu)
                            continue
                        dist, val, res = model.infer(x, s, t, reps, menu)
                        with self.subTest(x=x, beta=beta, sigma=sigma, s=s, t=t):
                            self.close(sum(dist.values()) + res, 1.0)
                            self.assertTrue(all(0.0 <= p <= 1.0 for p in dist.values()))
                            self.assertTrue(all(0.0 <= v <= 1.0 for v in val.values()))

    def test_two_valid_variants_and_one_shared_error_are_possible(self):
        menu = ['milo', 'milu', 'mily']
        reports = [(word, 0.5, str(i)) for i, word in enumerate(menu)]
        dist, validity, residual = Model(TRAIN_V, sigma=1).infer('mila', 1, 2, reports, menu)
        self.close(sum(dist.values()) + residual, 1.0)
        self.assertEqual(validity, {'0': 0.0, '1': 1.0, '2': 1.0})

    def test_report_order_and_id_renaming(self):
        menu = ['dari', 'daro', 'daru']
        reps = [('dari', 0.75, 'a'), ('daro', 0.3, 'b'), ('dari', 0.6, 'c')]
        m = Model(TRAIN_B, sigma=0.4)
        base = m.infer('dar', 1, 2, reps, menu)
        for perm in ([2, 0, 1], [1, 2, 0], [2, 1, 0]):
            self.assertEqual(m.infer('dar', 1, 2, [reps[i] for i in perm], menu), base)
        rename = {'a': 'z', 'b': 'm', 'c': 'b'}
        dist, val, res = m.infer('dar', 1, 2, [(o, p, rename[i]) for o, p, i in reps], menu)
        self.same((dist, {k: val[rename[k]] for k in 'abc'}, res), base)

    def test_legitimate_variants_are_symmetric_and_valid(self):
        menu = ['milo', 'milu', 'mily']
        m = Model(TRAIN_V)
        _, vu, _ = m.infer('mila', 1, 2, [('milu', 0.75, 'r')], menu)
        _, vy, _ = m.infer('mila', 1, 2, [('mily', 0.75, 'r')], menu)
        self.close(vu['r'], vy['r'])
        # Reporting both variants is not a conflict: no exception, both valid-leaning.
        _, both, _ = m.infer('mila', 1, 2, [('milu', 0.75, 'a'), ('mily', 0.75, 'b')], menu)
        self.close(both['a'], both['b'])

    def test_target_variants_split_mass(self):
        # Trap: no output can give both attested variants > 1/2; numbers are
        # probabilities of one sampled variant, not acceptability.
        dist, _, res = Model(TRAIN_V, alpha=1e-12).infer(
            'mila', 1, 2, [('milu', 0.75, 'r')], ['milo', 'milu', 'mily'])
        self.close(dist['milun'], 0.5, 1e-9)
        self.close(dist['milyn'], 0.5, 1e-9)
        self.close(res, 0.0, 1e-9)


class Lineages(Base):
    MENU = ['milo', 'milu']

    def test_copies_collapse_to_one_observation(self):
        m = Model(TRAIN_A)
        one = m.infer('mila', 1, 2, [('milo', 0.75, 'r1')], self.MENU)
        before = m.stats()['duplicate_reports']
        many = m.infer('mila', 1, 2, [('milo', 0.75, 'r1')] * 20, self.MENU)
        self.assertEqual(one, many)
        self.assertEqual(m.stats()['duplicate_reports'] - before, 19)

    def test_independent_lineages_accumulate(self):
        # K and N(milu) pay (1-p) per lineage in both regimes; N(milo) pays p.
        # Odds grow like 3^20, so the systematic regime does NOT cap them.
        reps = [('milo', 0.75, f'r{j:02d}') for j in range(20)]
        for sigma in (0.0, 0.25, 1.0):
            dist, val, _ = Model(TRAIN_A, sigma=sigma).infer('mila', 1, 2, reps, self.MENU)
            with self.subTest(sigma=sigma):
                self.assertLess(dist.get('milun', 0.0), 1e-6)
                self.assertTrue(all(v > 1 - 1e-6 for v in val.values()))

    def test_systematic_errors_discount_agreement(self):
        # Only N(milo) makes "milo" valid and its likelihood is regime-free;
        # every other hypothesis has C(milo) < 1, so C^1 > C^2 under sigma = 1.
        menu = ['milo', 'milu', 'mily']
        reps = [('milo', 0.75, 'a'), ('milo', 0.75, 'b')]
        v0 = Model(TRAIN_A, sigma=0.0).infer('mila', 1, 2, reps, menu)[1]['a']
        v1 = Model(TRAIN_A, sigma=1.0).infer('mila', 1, 2, reps, menu)[1]['a']
        self.assertLess(v1, v0)

    def test_invalid_reuse_and_bad_inputs(self):
        m = Model(TRAIN_A)
        bad = [
            [('milo', 0.75, 'r'), ('milu', 0.75, 'r')],   # same ID, other spelling
            [('milo', 0.75, 'r'), ('milo', 0.5, 'r')],    # same ID, other badge
            [('mile', 0.75, 'r')],                        # missing from menu
            [('milo', 0.0, 'r')], [('milo', 1.0, 'r')], [('milo', True, 'r')],
            [('milo', float('nan'), 'r')], [('milo', 0.5, 3)], [('milo', 0.5)],
        ]
        for reps in bad:
            with self.subTest(reps=reps), self.assertRaises(ValueError):
                m.infer('mila', 1, 2, reps, self.MENU)
        for menu in (['milu', 'milo'], ['milo', 'milo'], ['milo']):
            with self.subTest(menu=menu), self.assertRaises(ValueError):
                m.infer('mila', 1, 2, [], menu)
        many = [('milo', 0.75, f'r{j}') for j in range(MAX_LINEAGES + 1)]
        with self.assertRaises(ValueError):
            m.infer('mila', 1, 2, many, self.MENU)

    def test_corrections_and_withdrawals_match_cold_replay(self):
        menu = ['milo', 'milu', 'mily']
        warm = Model(TRAIN_A, cache_size=1)
        session = [
            [('milo', 0.75, 'r1')],
            [('milo', 0.75, 'r1'), ('mily', 0.4, 'r2')],
            [('milu', 0.75, 'r1'), ('mily', 0.4, 'r2')],   # r1 corrected
            [('milu', 0.75, 'r1')],                        # r2 withdrawn
        ]
        outs = []
        for i, active in enumerate(session):
            warm.infer('kila' if i % 2 else 'pila', 1, 2, [], menu)  # evict cache
            outs.append(warm.infer('mila', 1, 2, active, menu))
        for active, got in zip(session, outs):
            self.assertEqual(got, Model(TRAIN_A).infer('mila', 1, 2, active, menu))
        self.assertNotEqual(outs[0], outs[3])


class Misinformation(Base):
    MENU = ['dari', 'daro', 'daru']

    def test_minority_odds_formula(self):
        # Odds K_i : K_u = n_min * p * v / (n_maj * (1 - p) * C_maj(dari)),
        # C_maj(dari) = lam * 1 + (1 - lam) / 2 on W = {dari, daro}.
        p = 0.75
        ratios = {}
        for lam in (0.0, 0.5, 0.9):
            dist, _, _ = Model(TRAIN_B, alpha=1e-12, lam=lam).infer(
                'dar', 1, 2, [('dari', p, 'r')], self.MENU)
            ratios[lam] = dist['darin'] / dist['darun']
            self.close(ratios[lam], 2 * p / (3 * (1 - p) * (lam + (1 - lam) / 2)), 1e-6)
        # Grammar-supported wrong clue is discounted more as lam grows.
        self.assertGreater(ratios[0.0], ratios[0.5])
        self.assertGreater(ratios[0.5], ratios[0.9])

    def test_matched_pair_is_indistinguishable(self):
        # Trap: world 1 (minority true, gold darin) and world 2 (report wrong,
        # gold darun) present identical inputs; at most one can be top-1 right.
        reps = [('dari', 0.75, 'r')]
        out1 = Model(TRAIN_B).infer('dar', 1, 2, reps, self.MENU)
        out2 = Model(TRAIN_B).infer('dar', 1, 2, reps, self.MENU)
        self.assertEqual(out1, out2)
        top = max(out1[0], key=out1[0].get)
        self.assertLessEqual(sum(top == g for g in ('darin', 'darun')), 1)

    def test_valid_unsupported_gains_with_lam(self):
        # "daro" has zero grammar support, so every C_h(daro) falls as lam rises
        # while the only valid explanation, N(daro), is unchanged.
        vals = [Model(TRAIN_B, lam=lam).infer('dar', 1, 2, [('daro', 0.75, 'r')],
                                              self.MENU)[1]['r']
                for lam in (0.0, 0.5, 0.9)]
        self.assertLess(vals[0], vals[1])
        self.assertLess(vals[1], vals[2])

    def test_menu_composition_is_evidence(self):
        # Hazard from docstring: unreported menu items move the posterior.
        a = Model(TRAIN_A).infer('mila', 1, 2, [], ['milo', 'milu'])
        b = Model(TRAIN_A).infer('mila', 1, 2, [], ['milo', 'milu', 'mily'])
        self.assertNotEqual(a, b)


if __name__ == '__main__':
    unittest.main()
