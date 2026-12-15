use super::Edit::{self, Insert, Ranked, Replace, Top, Withdraw};

pub fn cases() -> Vec<(&'static str, Vec<Edit>)> {
    vec![
        (
            "warm-unanswered-withdrawal",
            vec![Insert(1, None), Top(&[2]), Withdraw(1), Top(&[2])],
        ),
        (
            "withdraw-masked-correction",
            vec![
                Insert(10, None),
                Insert(1, Some((1, "tulī"))),
                Top(&[2]),
                Replace(10, Some((1, "ferāvī"))),
                Ranked(&[2, 2]),
                Withdraw(10),
                Top(&[2]),
                Ranked(&[2]),
                Withdraw(1),
                Top(&[2]),
            ],
        ),
        (
            "withdraw-unanswered",
            vec![
                Insert(90, None),
                Withdraw(90),
                Replace(90, Some((1, "tulī"))),
                Insert(90, Some((1, "tulī"))),
                Withdraw(90),
                Ranked(&[2]),
            ],
        ),
        (
            "duplicate-support-under-a-stable-winner",
            vec![
                Insert(41, Some((3, "ferx"))),
                Insert(7, Some((3, "ferx"))),
                Ranked(&[3, 4]),
                Withdraw(41),
                Top(&[3, 4]),
                Ranked(&[3, 4]),
                Replace(7, Some((3, "fery"))),
                Ranked(&[3, 4]),
            ],
        ),
        (
            "late-answer-keeps-its-original-position",
            vec![
                Insert(90, None),
                Insert(12, Some((3, "fery"))),
                Ranked(&[3, 4]),
                Replace(90, Some((3, "ferx"))),
                Ranked(&[3, 4]),
                Replace(90, None),
                Ranked(&[3, 4]),
                Replace(90, Some((3, "fery"))),
                Ranked(&[3, 4]),
            ],
        ),
        (
            "redraw-targets-across-a-cross-cell-correction",
            vec![
                Insert(3, Some((1, "ferī"))),
                Top(&[2, 2, 7, 1, usize::MAX]),
                Ranked(&[1, 7, 2, 2]),
                Ranked(&[]),
                Replace(3, Some((2, "feristī"))),
                Ranked(&[2, 2, 7, 1, usize::MAX]),
                Top(&[1]),
                Top(&[2, 2, 7, 1, usize::MAX]),
            ],
        ),
        (
            "rejected-edits-and-fresh-id-correction",
            vec![
                Insert(19, Some((5, "ferx"))),
                Ranked(&[5, 6]),
                Insert(19, Some((6, "fery"))),
                Replace(20, Some((5, "fery"))),
                Withdraw(20),
                Ranked(&[5, 6]),
                Withdraw(19),
                Ranked(&[5, 6]),
                Replace(19, Some((5, "fery"))),
                Withdraw(19),
                Insert(19, Some((5, "fery"))),
                Ranked(&[5, 6]),
                Insert(20, Some((5, "fery"))),
                Ranked(&[5, 6]),
            ],
        ),
    ]
}

pub fn expected(case: &str) -> Vec<bool> {
    match case {
        "warm-unanswered-withdrawal" => vec![true; 2],
        "withdraw-masked-correction" => vec![true; 5],
        "withdraw-unanswered" => vec![true, true, false, false, false],
        "duplicate-support-under-a-stable-winner" => vec![true; 4],
        "late-answer-keeps-its-original-position" => vec![true; 5],
        "redraw-targets-across-a-cross-cell-correction" => vec![true, true],
        "rejected-edits-and-fresh-id-correction" => {
            vec![true, false, false, false, true, false, false, false, true]
        }
        _ => Vec::new(),
    }
}
