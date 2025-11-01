use pleco::{BitMove, Board};
use super::Score;

pub fn move_interest(board: &Board, m: &BitMove) -> Score {
    let mut interest: Score = 0;

    if board.gives_check(*m) { interest += 100 };
    if board.checkmate() { interest += 99999 };
    if board.is_capture_or_promotion(*m) { interest += 100 };

    return interest
}