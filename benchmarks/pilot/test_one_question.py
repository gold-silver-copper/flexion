import unittest

from one_question import OPTIONS, SLOTS, TASKS, evaluate, fit, outcome, training_effects, words


def sample(x):
    for t in SLOTS:
        # Only cell six can rescue a whole triple, and it cannot reveal itself.
        yield x, t, {i: i == 6 for i in range(7) if i != t}, set()


class OneQuestion(unittest.TestCase):
    def test_one_clue_for_three_and_matched_budgets(self):
        plan = fit(sample('train'))('held')
        self.assertEqual(len(TASKS), 20)
        for choices in plan.values():
            for ts in TASKS:
                self.assertIn(choices[ts], (0, *OPTIONS[ts]))
        report = evaluate([('held', plan)], sample('held'))
        for rate in (25, 50, 75, 100):
            for label in ('first', 'lookup', 'local'):
                self.assertEqual(report[f'{label}-{rate}']['attempts'], rate//5)
        self.assertEqual(report['lookup-positive']['attempts'], 10)
        self.assertEqual(report['lookup-positive']['perfect'], 10)
        self.assertEqual(report['lookup-positive']['fix'], 30)
        self.assertEqual(report['first-100']['perfect'], 0)
        self.assertEqual(report['oracle']['perfect'], 10)
        change = report['lookup-100']['versus']['first-100']
        self.assertEqual(change['ci'], [50, 50])
        self.assertEqual(change['net_without_best'], 0)

    def test_batch_reference_records_complete_rescue_and_abstention(self):
        stats = list(training_effects(list(sample('train')), {'train': 1}))
        for ts, row in zip(TASKS, stats, strict=True):
            self.assertEqual(row['eligible'], 1)
            self.assertEqual(row['bare'], 0)
            if 6 in ts:
                self.assertIsNone(row['choice'])
            else:
                self.assertEqual(row['choice'], 6)
                self.assertEqual(row['effects']['6'], [1, 1, 0, 3, 0])

    def test_support_combines_nonadjacent_relatives(self):
        rows = [row for x in 'abc' for row in sample(x)]
        stats = list(training_effects(rows, {'a': 1, 'b': 2, 'c': 1}))
        self.assertEqual(stats[0]['families'], 2)
        self.assertEqual(stats[0]['support']['6'], [2, 0, 2])

    def test_missing_response_falls_back_for_whole_task(self):
        rows = list(sample('held'))
        del rows[0][2][6]
        _, word = next(words(rows))
        self.assertEqual(outcome(word, (1, 2, 3), 6), outcome(word, (1, 2, 3), 0))
        with self.assertRaises(ValueError):
            outcome(word, (1, 2, 3), 2)
        with self.assertRaises(ValueError):
            list(words(rows[:-1]))
        with self.assertRaises(ValueError):
            list(words(reversed(rows)))

    def test_cell_gain_need_not_make_a_complete_triple(self):
        rows = list(sample('held'))
        for _, t, hits, _ in rows:
            hits[0] = t == 6
            if t != 1:
                hits[1] = False
            if t != 6:
                hits[6] = t == 1
        report = evaluate([('held', fit(rows)('held'))], rows)
        self.assertEqual(report['lookup-positive']['attempts'], 0)
        self.assertEqual(report['oracle']['perfect'], 0)
