use pleco::{BitMove, Board};

use crate::ai::eval::{evaluate, Score};

pub mod eval;
pub mod squares;

pub fn negamax(board: &mut Board, depth: u32, mut alpha: Score, beta: Score) -> Score {
    if depth == 0 || board.stalemate() || board.checkmate() {
        return evaluate(board, board.turn());
    }

    let mut best_score: Score = Score::MIN + 1;

    for mv in board.generate_moves() {
        board.apply_move(mv);
        let score: Score = -negamax(board, depth - 1, -beta, -alpha);
        board.undo_move();

        if score >= beta {
            return score;  // prune
        }

        if score > best_score {
            best_score = score;
        }

        alpha = std::cmp::max(alpha, score);
    }

    return best_score;
}

pub fn find_best_move_sync(board: &mut Board, depth: u32) -> Option<BitMove> {
    let mut best_move = None;
    let mut best_score: Score = Score::MIN + 1;

    let mut alpha: Score = Score::MIN + 1;
    let beta: Score = Score::MAX - 1;

    for mv in board.generate_moves() {
        /* doing this at the root is ok because generally we only make a few copies
         * (up to about 40). But inside negamax(), we want to play the move on one
         * of these copies, simply because it's much faster than allocating a new
         * board each time. 
         */
        board.apply_move(mv);
        let score: Score = -negamax(board, depth - 1, -beta, -alpha);
        board.undo_move();

        if score > best_score {
            best_score = score;
            best_move = Some(mv);
        }

        alpha = std::cmp::max(alpha, score);
    }

    return best_move;
}
