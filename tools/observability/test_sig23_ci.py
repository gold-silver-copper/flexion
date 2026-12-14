import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import sig23_ci as ci


class WorkflowTests(unittest.TestCase):
    def test_plan_is_fail_closed(self):
        codes, pins = ci.plan('all')
        self.assertEqual(len(codes), 27)
        self.assertEqual(ci.plan('afb')[0], ['afb'])
        self.assertEqual(set(pins), {f'{code}.{ext}' for code in codes for ext in ('trn', 'dev')})
        with self.assertRaises(ValueError):
            ci.plan('../other')
        with patch.object(ci, 'PINS') as manifest:
            manifest.read_text.return_value = '0' * 64 + '  ../afb.dev'
            with self.assertRaises(ValueError):
                ci.plan('all')

    def test_paired_histogram_does_not_export_private_rows(self):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)

            def save(phase, **fields):
                path = work / f'afb.{phase}.json'
                path.write_text(json.dumps(dict(code='afb', phase=phase, **fields)))

            rows = [dict(key=f'private-key-{i // 2}', gold='private-label') for i in range(1000)]
            save('full', report=dict(fit_rows=80, rows=rows))
            save('ensemble', fit_rows=80, covered=700, correct=0, answers=[None] * 1000)
            answers = ['private-label'] * 2 + ['private-output'] * 998
            save('stability', fit_rows=80, covered=700, available=720, correct=2, answers=answers)
            result = ci.compare('afb', work, 'full')
            self.assertNotIn('private-', json.dumps(result))
            self.assertEqual(result['histogram'], [[0, 2, 499], [2, 2, 1]])
            self.assertEqual(result['fix'], 2)
            save('stability', fit_rows=80, covered=699, available=720, correct=2, answers=answers)
            with self.assertRaisesRegex(ValueError, 'coverage drift'):
                ci.compare('afb', work, 'full')
