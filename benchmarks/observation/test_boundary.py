"""Independent audit cases beyond the first prospective customer traces."""
import unittest
from application import joint, lab, single, teaching
from owner import Session


class Boundary(unittest.TestCase):
    def test_after_retract_old_projectors_work_again(self):
        train = teaching()
        for name, model in [('grammar', None), ('templates', lab.templates.Model(train)),
                            ('joins', lab.joins.Model(train)), ('codec', lab.codec.Model(train))]:
            caller = single(model, name)
            session = Session(('skol',), caller)
            session.add('skolu', 2, 'skol')
            session.add('skoli', 2, 'skol')
            with self.assertRaises(NotImplementedError):
                session.view()
            session.retract('skolu', 2, 'skol')
            self.assertEqual(session.view()['branches']['skol'], caller('skol', 2, ('skoli',)))

    def test_surface_identity_is_literal_not_orthographic(self):
        caller = joint(lab.noisy.Model(teaching()))
        session = Session(('skol', 'skola'), caller)
        session.add('skóli', 2, '?')
        prior = session.view()
        with self.assertRaises(ValueError):
            session.retract('sko\u0301li', 2, '?')
        self.assertEqual(prior, session.view())
        session.resolve('skóli', 2, 'skola')
        self.assertEqual(prior['branches']['skola'], session.view()['branches']['skola'])
        self.assertEqual(caller('skol', None, ()), session.view()['branches']['skol'])

    def test_copy_information_lost_at_owner_boundary(self):
        # Two adds do not distinguish one copied source from two reporters.
        # Show the distinction is observable to the underlying kernel.
        model = lab.noisy.Model(teaching())
        call = joint(model)
        app = Session(('dar',), call)
        app.add('dari', 1, 'dar')
        one = app.view()
        app.add('dari', 1, 'dar')
        two = app.view()
        self.assertNotEqual(one, two)
        reports = [('dari', .75, '0')]
        menu = sorted({'dar', 'dari', 'daru', 'dara'})
        self.assertEqual(model.infer('dar', 1, 2, reports, menu),
                         model.infer('dar', 1, 2, reports * 2, menu))
        self.assertNotEqual(one['branches']['dar'][2][0], two['branches']['dar'][2][0])

    def test_cannot_infer_ownership_from_display_order(self):
        def project(x, s, forms):
            return (x, s, forms)
        a = Session(('x', 'y'), project)
        b = Session(('y', 'x'), project)
        for caller in (a, b):
            caller.add('y', 1, '?')
            caller.add('yz', 1, 'y')
        self.assertEqual(a.view(), b.view())
        self.assertEqual(a.view()['branches']['x'][2], ('y',))
        self.assertEqual(a.view()['branches']['y'][2], ('y', 'yz'))
