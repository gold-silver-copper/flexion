"""Wave 2 · Arm 3 (marginal vs coherent joint Bayes) and Arm 4 (robust minimax/maximin/dominance).

Implements Inventor 2B's specification on top of noisy.Model's class signatures
and transfer distributions. Normalizes ONCE per history (never splitting mass
across legitimate variants), supports optional aligned-bundle sensitivity for
nonzero mix inference, 1-question EVSI for Application A, open-construction
factorial, and 12/36-scenario ambiguity-set robust decision rules.
"""
from collections import defaultdict
import math
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
_INF_DIR = str(ROOT / "inference")
if _INF_DIR not in sys.path:
    sys.path.append(_INF_DIR)
import noisy  # noqa: E402
import contracts as ct  # noqa: E402


def _clamp_prob(p):
    return min(0.99, max(0.01, p))


def scenario_grid(pi0, multi_lineage=False):
    """Predeclared ambiguity grid Theta(pi0) with zero privileged knowledge."""
    pis = sorted({_clamp_prob(pi0 - 0.15), _clamp_prob(pi0), _clamp_prob(pi0 + 0.15), _clamp_prob(1.0 - pi0)})
    lams = (0.1, 0.5, 0.9)
    sigs = (0.0, 0.25, 0.75) if multi_lineage else (0.25,)
    return [(pi, lam, sig) for pi in pis for lam in lams for sig in sigs]


class CoherentModel:
    """Whole-request latent paradigm x noisy-channel model.

    Wraps noisy.Model's _match(x) and _transfer(f, a, b) without modifying frozen
    benchmarks/inference/noisy.py.
    """

    def __init__(self, train, alpha=1.0, beta=1.0, sigma=0.25, lam=0.5, eta=0.5,
                 aligned_bundles=False):
        self.base = noisy.Model(train, alpha=alpha, beta=beta, sigma=sigma, lam=lam, eta=eta)
        self.alpha = float(alpha)
        self.eta = float(eta)
        self.sigma = float(sigma)
        self.lam = float(lam)
        self.aligned_bundles = bool(aligned_bundles)
        self._trans_cache = {}
        self.stats = defaultdict(int)

    def _transfer(self, f, a, b):
        key = (f, a, b)
        hit = self._trans_cache.get(key)
        if hit is not None:
            self.stats["transfer_cache_hits"] += 1
            return hit
        self.stats["transfer_cache_misses"] += 1
        res = self.base._transfer(f, a, b)
        if len(self._trans_cache) >= 16384:
            self._trans_cache.clear()
        self._trans_cache[key] = res
        return res

    def build_atoms(self, x, s, menu):
        """Construct channel-independent latent atoms for (x, s, menu).

        Each known atom is dict(kind='K', prior=w, V=source_set, forms=6_tuple_of_sets,
        alts=list_of_6_tuples_of_sets_for_coherent_bundles).
        Each novel atom is dict(kind='N', prior=w, V=source_set, f=f_or_None).
        """
        matched = self.base._match(x)
        self.stats["matched_classes"] += len(matched)
        atoms = []
        support = defaultdict(float)

        for forms, n in matched:
            v_set = frozenset(forms[s - 1])
            for v in v_set:
                support[v] += n
            # Check whether any slot has >1 variant for aligned-bundle sensitivity
            max_v = max(len(c) for c in forms)
            if self.aligned_bundles and max_v > 1:
                # Split prior equally between rectangular and lexically aligned alternatives
                rect_forms = tuple(frozenset(c) for c in forms)
                atoms.append(dict(kind="K", prior=0.5 * n, V=v_set, forms=rect_forms, alts=[rect_forms]))
                alts = []
                for j in range(max_v):
                    alt = tuple(frozenset((c[j % len(c)],)) for c in forms)
                    alts.append(alt)
                atoms.append(dict(kind="K", prior=0.5 * n, V=v_set, forms=rect_forms, alts=alts))
                self.stats["expanded_bundle_atoms"] += 1
            else:
                rect_forms = tuple(frozenset(c) for c in forms)
                atoms.append(dict(kind="K", prior=float(n), V=v_set, forms=rect_forms, alts=[rect_forms]))

        m_len = len(menu)
        for f in list(menu) + [None]:
            w = self.alpha * (self.eta if f is None else (1.0 - self.eta) / m_len)
            v_set = frozenset((f,)) if f is not None else frozenset()
            atoms.append(dict(kind="N", prior=w, V=v_set, f=f))
            self.stats["novel_atoms"] += 1

        return atoms, support

    def build_bare_atoms(self, x):
        """Channel-independent atoms for the no-clue bare contract (known + novel f=None only)."""
        matched = self.base._match(x)
        atoms = []
        for forms, n in matched:
            rect_forms = tuple(frozenset(c) for c in forms)
            atoms.append(dict(kind="K", prior=float(n), V=frozenset(), forms=rect_forms, alts=[rect_forms]))
        atoms.append(dict(kind="N", prior=self.alpha, V=frozenset(), f=None))
        return atoms, defaultdict(float)

    def posterior(self, atoms, support, menu, reports, lam=None, sigma=None):
        """Compute normalized posterior weights over `atoms` ONCE per history.

        `reports`: list of (spelling, badge_prob, lineage_id). Exact duplicate
        (spelling, badge, lid) deduplicated; conflicting lid raises ValueError.
        Returns (weights_list, validity_by_lid).
        """
        lam = self.lam if lam is None else lam
        sigma = self.sigma if sigma is None else sigma
        mset = set(menu)
        lin = {}
        for o, p, lid in reports:
            if lid in lin:
                if lin[lid] != (o, p):
                    raise ValueError(f"conflicting lineage {lid!r}")
                continue
            lin[lid] = (o, p)
        ids = sorted(lin)
        obs = [lin[i] for i in ids]
        self.stats["posterior_calls"] += 1

        if not obs:
            tot = sum(a["prior"] for a in atoms)
            return [a["prior"] / tot for a in atoms], {}

        g_menu = sum(support[m] for m in menu)
        reported = sorted({o for o, _ in obs})

        # Fast path for single lineage (exact same algebra as noisy.py; sigma cancels!)
        if len(obs) == 1:
            o, pi = obs[0]
            unnorm = []
            v_num = 0.0
            for atom in atoms:
                vs = atom["V"]
                n_w = len(menu) - sum(1 for v in vs if v in mset)
                g_w = g_menu - sum(support[v] for v in vs if v in mset)
                a_term = (pi / len(vs)) if o in vs else 0.0
                if o in vs or n_w == 0:
                    c_o = 0.0
                else:
                    u = 1.0 / n_w
                    g = support[o] / g_w if g_w > 1e-12 else u
                    c_o = lam * g + (1.0 - lam) * u
                b_term = (1.0 - pi) * c_o
                w_post = atom["prior"] * (a_term + b_term)
                unnorm.append(w_post)
                v_num += atom["prior"] * a_term
            z = sum(unnorm)
            if not (z > 0.0 and math.isfinite(z)):
                raise ValueError("zero posterior support")
            return [w / z for w in unnorm], {ids[0]: min(1.0, max(0.0, v_num / z))}

        # Multi-lineage path with shared-error regime sigma (matches noisy.py exactly)
        terms = []
        for atom in atoms:
            vs = atom["V"]
            n_w = len(menu) - sum(1 for v in vs if v in mset)
            g_w = g_menu - sum(support[v] for v in vs if v in mset)

            def corrupt(w, vs=vs, n_w=n_w, g_w=g_w):
                if w in vs or n_w == 0:
                    return 0.0
                u = 1.0 / n_w
                g = support[w] / g_w if g_w > 1e-12 else u
                return lam * g + (1.0 - lam) * u

            a_vec = [p / len(vs) if o in vs else 0.0 for o, p in obs]
            cw = {w: corrupt(w) for w in reported}
            b_vec = [(1.0 - p) * cw[o] for o, p in obs]
            terms.append((atom["prior"], a_vec, b_vec, cw))

        scale = [
            max(max(a[j] + b[j], a[j] + 1.0 - obs[j][1]) for _, a, b, _ in terms)
            for j in range(len(obs))
        ]
        unnorm = []
        v_num = [0.0] * len(obs)
        for prior_w, a_raw, b_raw, cw in terms:
            a = [a_raw[j] / scale[j] for j in range(len(obs))]
            b = [b_raw[j] / scale[j] for j in range(len(obs))]
            p_ind, ex = noisy._excl([a[j] + b[j] for j in range(len(obs))])
            v_ind = [a[j] * ex[j] for j in range(len(obs))]
            all_valid, _ = noisy._excl(a)
            rest = max(0.0, 1.0 - sum(cw[w] for w in reported if cw[w] > 0.0))
            p_sys = rest * all_valid
            v_sys = [rest * all_valid] * len(obs)
            for w in reported:
                if cw[w] <= 0.0:
                    continue
                fac = [a[j] + (1.0 - obs[j][1]) / scale[j] * (obs[j][0] == w) for j in range(len(obs))]
                tot, exw = noisy._excl(fac)
                p_sys += cw[w] * tot
                for j in range(len(obs)):
                    v_sys[j] += cw[w] * a[j] * exw[j]
            unnorm.append(prior_w * ((1.0 - sigma) * p_ind + sigma * p_sys))
            for j in range(len(obs)):
                v_num[j] += prior_w * ((1.0 - sigma) * v_ind[j] + sigma * v_sys[j])
        z = sum(unnorm)
        if not (z > 0.0 and math.isfinite(z)):
            raise ValueError("zero posterior support")
        return [w / z for w in unnorm], {ids[j]: min(1.0, max(0.0, v_num[j] / z)) for j in range(len(obs))}

    def candidate_masks(self, x, s, ts, atoms, candidates):
        """Precompute channel-independent per-atom acceptance probabilities for each candidate triple.

        Returns dict with:
          - I[k][i]: P(candidate k in C_T | atom i)
          - J[k][i]: P(all cells of candidate k in V_c | atom i)
          - cell_ok[k][j][i]: P(candidate k cell j in V_{ts[j]} | atom i)
        """
        n_a = len(atoms)
        k_len = len(candidates)
        I = [[0.0] * n_a for _ in range(k_len)]
        J = [[0.0] * n_a for _ in range(k_len)]
        J0 = [[0.0] * n_a for _ in range(k_len)]
        is_known = [atom["kind"] == "K" for atom in atoms]
        cell_ok = [[[0.0] * n_a for _ in range(len(ts))] for _ in range(k_len)]

        # Precompute novel transfer dicts per atom
        novel_trans = {}
        for i, atom in enumerate(atoms):
            if atom["kind"] == "N":
                f = atom["f"]
                novel_trans[i] = [
                    self._transfer(f, s, t)[0] if f is not None else self._transfer(x, 0, t)[0]
                    for t in ts
                ]

        for k, cand in enumerate(candidates):
            for i, atom in enumerate(atoms):
                if atom["kind"] == "K":
                    forms = atom["forms"]
                    all_v = True
                    for j, t in enumerate(ts):
                        ok = cand[j] in forms[t - 1]
                        cell_ok[k][j][i] = 1.0 if ok else 0.0
                        if not ok:
                            all_v = False
                    J[k][i] = 1.0 if all_v else 0.0
                    if all_v:
                        if len(atom["alts"]) == 1:
                            I[k][i] = 1.0
                        else:
                            I[k][i] = 1.0 if any(
                                all(cand[j] in alt[t - 1] for j, t in enumerate(ts))
                                for alt in atom["alts"]
                            ) else 0.0
                else:
                    # Novel atom: conditionally independent slot transfers given f
                    prod = 1.0
                    td = novel_trans[i]
                    for j in range(len(ts)):
                        p_j = td[j].get(cand[j], 0.0)
                        cell_ok[k][j][i] = p_j
                        prod *= p_j
                    I[k][i] = prod
                    J[k][i] = prod
        # Exact joint acceptance of (y0, y_k) per atom without squaring novel shared cells!
        y0 = candidates[0]
        for k, cand in enumerate(candidates):
            for i in range(n_a):
                if is_known[i]:
                    J0[k][i] = I[0][i] * I[k][i]
                else:
                    # Novel atom draws one form per cell: y0[j] and cand[j] both accepted
                    # iff they are the same string (probability cell_ok[0][j][i]), else 0.
                    if cand == y0:
                        J0[k][i] = I[0][i]
                    elif any(y0[j] != cand[j] for j in range(len(ts))):
                        J0[k][i] = 0.0
                    else:
                        J0[k][i] = I[0][i]
        self.stats["candidates_masked"] += k_len
        return dict(I=I, J=J, J0=J0, is_known=is_known, cell_ok=cell_ok, cands=tuple(candidates))

    def moments_from_weights(self, weights, masks, candidates, mode="coherent"):
        """Compute per-candidate (p_y, b_y, m_y, p_0y) under `coherent` (3b) or `marginal` (3a)."""
        I, J, J0, is_known, cell_ok = masks["I"], masks["J"], masks["J0"], masks["is_known"], masks["cell_ok"]
        orig_cands = masks["cands"]
        k_len = len(candidates)
        n_t = len(cell_ok[0])
        out = []

        if mode == "coherent":
            p0 = sum(w * I[0][i] for i, w in enumerate(weights) if w)
            for k in range(k_len):
                ik, jk, j0k = I[k], J[k], J0[k]
                py = 0.0
                p0y = 0.0
                my = 0.0
                for i, w in enumerate(weights):
                    if not w:
                        continue
                    v_i = ik[i]
                    py += w * v_i
                    p0y += w * j0k[i]
                    if jk[i] > v_i:
                        my += w * (jk[i] - v_i)
                by = 0.0 if orig_cands[k] == orig_cands[0] else max(0.0, p0 - p0y)
                out.append((py, by, my, p0y))
            return out

        if mode == "marginal":
            # Independent per-slot posterior acceptability products; m_y == 0
            p0_cells = [sum(w * cell_ok[0][j][i] for i, w in enumerate(weights) if w) for j in range(n_t)]
            p0 = 1.0
            for v in p0_cells:
                p0 *= v
            y0 = orig_cands[0]
            for k in range(k_len):
                yk = orig_cands[k]
                py = 1.0
                p0y = 1.0
                for j in range(n_t):
                    c_k = cell_ok[k][j]
                    c_0 = cell_ok[0][j]
                    pk_j = sum(w * c_k[i] for i, w in enumerate(weights) if w)
                    if y0[j] == yk[j]:
                        p0k_j = p0_cells[j]
                    else:
                        p0k_j = sum(w * c_0[i] * c_k[i] for i, w in enumerate(weights) if w and is_known[i])
                    py *= pk_j
                    p0y *= p0k_j
                by = 0.0 if yk == y0 else max(0.0, p0 - p0y)
                out.append((py, by, 0.0, p0y))
            return out

        raise ValueError(f"unknown mode {mode!r}")

    def terminal_risks(self, app, weights, masks, candidates, mode="coherent", open_mode=False):
        """Return {action: expected_loss} for all legal terminal actions in `app`."""
        moments = self.moments_from_weights(weights, masks, candidates, mode=mode)
        same_01 = (len(candidates) < 2) or (candidates[0] == candidates[1])
        p0, _, m0, _ = moments[0]
        risks = {"ignore": ct.expected_commit_loss_from_moments(app, p0, 0.0, m0)}

        if app in ("A", "B", "C", "C_prime"):
            risks["abstain"] = float(ct.LOSS_ROWS[app]["abstain"][0])

        if not same_01:
            p1, b1, m1, p01 = moments[1]
            risks["trust"] = ct.expected_commit_loss_from_moments(app, p1, b1, m1)
            if app in ("A", "C_prime"):
                risks["kb0"] = ct.expected_shortlist_loss_from_moments(app, p0, p1, p01)
                risks["kb1"] = ct.expected_shortlist_loss_from_moments(app, p1, p0, p01)

        if open_mode and len(candidates) > 2:
            # Score open candidates k >= 2 explicitly as open:<idx> (distinct from fixed trust!)
            for k in range(2, len(candidates)):
                pk, bk, mk, p0k = moments[k]
                risks[f"open:{k}"] = ct.expected_commit_loss_from_moments(app, pk, bk, mk)
                if app in ("A", "C_prime") and candidates[k] != candidates[0]:
                    risks[f"open_kb:{k}"] = ct.expected_shortlist_loss_from_moments(app, pk, p0, p0k)

        return risks, moments

    def rbnc_from_weights(self, weights, masks, same_01, mode="coherent"):
        """Return calibrated (pR, pB, pN, pC) probabilities for calibration grading."""
        if same_01:
            moments = self.moments_from_weights(weights, masks, [0], mode=mode)
            p0 = min(1.0, max(0.0, moments[0][0]))
            return (0.0, 0.0, 1.0 - p0, p0)
        moments = self.moments_from_weights(weights, masks, [0, 1], mode=mode)
        p0 = moments[0][0]
        p1, _, _, p01 = moments[1]
        pC = min(1.0, max(0.0, p01))
        pR = min(1.0, max(0.0, p1 - p01))
        pB = min(1.0, max(0.0, p0 - p01))
        pN = max(0.0, 1.0 - pC - pR - pB)
        tot = pR + pB + pN + pC
        return (pR / tot, pB / tot, pN / tot, pC / tot) if tot > 0 else (0.25,) * 4

    def reply_kernel(self, x, s, q, atoms, silence_prob=0.0):
        """Build sparse reply kernel K_q(reply | atom_i) for legal non-target slot q."""
        edges = defaultdict(list)  # reply -> [(atom_i, prob)]
        non_sil = 1.0 - silence_prob
        for i, atom in enumerate(atoms):
            if silence_prob > 0.0:
                edges["⊥"].append((i, silence_prob))
            if atom["kind"] == "K":
                # Draw uniformly over alternatives, then uniformly over slot q variants
                n_alts = len(atom["alts"])
                per_form = defaultdict(float)
                for alt in atom["alts"]:
                    vs = alt[q - 1]
                    for form in vs:
                        per_form[form] += non_sil / (n_alts * len(vs))
                for form, pr in per_form.items():
                    edges[form].append((i, pr))
            else:
                f = atom["f"]
                dist, rem = self._transfer(f, s, q) if f is not None else self._transfer(x, 0, q)
                for form, pr in dist.items():
                    if pr > 0.0:
                        edges[form].append((i, non_sil * pr))
                if rem > 0.0:
                    edges["<UNK>"].append((i, non_sil * rem))
        self.stats["reply_edges"] += sum(len(v) for v in edges.values())
        return edges

    def eval_ask_evsi(self, app, x, s, q, weights, atoms, masks, candidates,
                      mode="coherent", silence_prob=0.0, ask_cost=0.2):
        """Exact 1-question expected loss under Application A (charging ask_cost on EVERY attempt)."""
        edges = self.reply_kernel(x, s, q, atoms, silence_prob=silence_prob)
        n_a = len(atoms)
        total = ask_cost
        reply_actions = {}
        for reply, atom_probs in edges.items():
            child = [0.0] * n_a
            mass = 0.0
            for i, pr in atom_probs:
                v = weights[i] * pr
                if v > 0.0:
                    child[i] = v
                    mass += v
            if mass <= 1e-15:
                continue
            inv = 1.0 / mass
            child_norm = [v * inv for v in child]
            c_risks, _ = self.terminal_risks(app, child_norm, masks, candidates, mode=mode)
            best_a, best_l = ct.choose_min_action(app, c_risks)
            total += mass * best_l
            reply_actions[reply] = best_a
        return total, reply_actions


# ---------------------------------------------------------------------------
# Arm 4: Ambiguity-set robust decision rules (4a minimax regret, 4b maximin, 4c dominance)
# ---------------------------------------------------------------------------

def precompute_scenario_weights(model, atoms, support, menu, reports, pi0, multi_lineage=False, grid=None):
    """Compute scenario posteriors ONCE per history for reuse across all triples and apps."""
    grid = scenario_grid(pi0, multi_lineage=multi_lineage) if grid is None else list(grid)
    out = []
    for pi, lam, sig in grid:
        adj_reports = [(o, pi, lid) for o, _, lid in reports] if reports else []
        w, _ = model.posterior(atoms, support, menu, adj_reports, lam=lam, sigma=sig)
        out.append(w)
    return grid, out


def robust_decisions(model, app, atoms, support, menu, reports, masks, candidates,
                     pi0, multi_lineage=False, grid=None, ask_q=None, x=None, s=None,
                     silence_prob=0.0, ask_cost=0.2, scen_weights=None):
    """Evaluate Arm 4a (minimax regret), Arm 4b (maximin), and Arm 4c (dominance)
    over the predeclared ambiguity set Theta(pi0).

    If `grid` has length 1 (singleton), 4a, 4b, and 4c all collapse identically to Arm 3b!
    For Application A asking (`ask_q is not None`), constructs ONE dynamically consistent
    contingent policy [reply -> action] and evaluates that SAME map under every scenario.
    """
    if scen_weights is None:
        grid, scen_weights = precompute_scenario_weights(
            model, atoms, support, menu, reports, pi0, multi_lineage=multi_lineage, grid=grid,
        )
    else:
        grid = scenario_grid(pi0, multi_lineage=multi_lineage) if grid is None else list(grid)
    model.stats["robust_scenarios"] += len(grid)

    # Precompute terminal risk vector for every scenario in grid
    scen_risks = []
    scen_min = []
    for w in scen_weights:
        risks, _ = model.terminal_risks(app, w, masks, candidates, mode="coherent")
        scen_risks.append(risks)
        scen_min.append(min(risks.values()))

    actions = list(scen_risks[0].keys())

    # Optional ask action for App A: ONE fixed contingent policy per robust rule (no theta oracle!)
    if ask_q is not None and app == "A":
        edges = model.reply_kernel(x, s, ask_q, atoms, silence_prob=silence_prob)
        n_a = len(atoms)
        # For each reply, choose ONE action using minimax regret across supported scenarios
        reply_map = {}
        reply_masses = [{} for _ in range(len(grid))]
        reply_scen_risks = [{} for _ in range(len(grid))]
        for reply, atom_probs in edges.items():
            supp_risks = []
            for si, w in enumerate(scen_weights):
                child = [0.0] * n_a
                mass = 0.0
                for i, pr in atom_probs:
                    v = w[i] * pr
                    if v > 0.0:
                        child[i] = v
                        mass += v
                if mass > 1e-15:
                    inv = 1.0 / mass
                    cn = [v * inv for v in child]
                    cr, _ = model.terminal_risks(app, cn, masks, candidates, mode="coherent")
                    reply_masses[si][reply] = mass
                    reply_scen_risks[si][reply] = cr
                    supp_risks.append(cr)
            if supp_risks:
                # Choose single contingent action for this reply by minimax regret
                s_mins = [min(cr.values()) for cr in supp_risks]
                reg = {
                    a: max(cr[a] - s_mins[idx] for idx, cr in enumerate(supp_risks))
                    for a in actions
                }
                reply_map[reply], _ = ct.choose_min_action(app, reg)

        ask_key = f"ask:{ask_q}"
        for si in range(len(grid)):
            r_ask = ask_cost + sum(
                mass * reply_scen_risks[si][reply][reply_map[reply]]
                for reply, mass in reply_masses[si].items()
            )
            scen_risks[si][ask_key] = r_ask
            if r_ask < scen_min[si]:
                scen_min[si] = r_ask
        actions.append(ask_key)

    # 4a: Minimax regret
    max_regret = {
        a: max(scen_risks[si][a] - scen_min[si] for si in range(len(grid)))
        for a in actions
    }
    act_4a, _ = ct.choose_min_action(app, max_regret)

    # 4b: Maximin (worst-case expected loss)
    max_loss = {
        a: max(scen_risks[si][a] for si in range(len(grid)))
        for a in actions
    }
    act_4b, _ = ct.choose_min_action(app, max_loss)

    # 4c: Dominance-filtered hedge / guaranteed-EVSI ask, fallback to minimax regret
    if len(grid) == 1:
        act_4c = act_4a
    else:
        eps = 1e-12
        # Eliminate strictly Pareto-dominated actions (weakly worse everywhere, strictly worse somewhere)
        undom = []
        for a in actions:
            dominated = False
            for b in actions:
                if b == a:
                    continue
                if all(scen_risks[si][b] <= scen_risks[si][a] + eps for si in range(len(grid))) and \
                   any(scen_risks[si][b] < scen_risks[si][a] - eps for si in range(len(grid))):
                    dominated = True
                    break
            if not dominated:
                undom.append(a)

        # Check guaranteed-EVSI ask first if present
        ask_wins = [
            a for a in undom if a.startswith("ask:") and
            min(min(scen_risks[si][t] for t in actions if not t.startswith("ask:")) - scen_risks[si][a]
                for si in range(len(grid))) > eps
        ]
        if ask_wins:
            act_4c = max(ask_wins, key=lambda a: min(
                min(scen_risks[si][t] for t in actions if not t.startswith("ask:")) - scen_risks[si][a]
                for si in range(len(grid))
            ))
        else:
            # Check if any surviving action dominates incumbent 'ignore'
            dom_inc = [
                a for a in undom if a != "ignore" and
                all(scen_risks[si][a] <= scen_risks[si]["ignore"] + eps for si in range(len(grid))) and
                any(scen_risks[si][a] < scen_risks[si]["ignore"] - eps for si in range(len(grid)))
            ]
            if dom_inc:
                act_4c, _ = ct.choose_min_action(app, {a: max_regret[a] for a in dom_inc})
            elif "ignore" in undom and "trust" in undom:
                # Both survive -> prefer undominated hedge (kb0/kb1 in A/C', abstain in B/C)
                hedges = [a for a in ("kb0", "kb1", "abstain") if a in undom]
                if hedges:
                    act_4c, _ = ct.choose_min_action(app, {a: max_regret[a] for a in hedges})
                else:
                    act_4c, _ = ct.choose_min_action(app, {a: max_regret[a] for a in undom})
            else:
                act_4c, _ = ct.choose_min_action(app, {a: max_regret[a] for a in undom})

    result = {
        "robust_minimax_regret": act_4a,
        "robust_maximin": act_4b,
        "robust_dominance": act_4c,
    }
    if ask_q is not None and app == "A":
        result["ask_reply_map"] = reply_map
    return result
