use super::{rook::generate_rook_pseudolegals, bishop::generate_bishop_pseudolegals, Piece, Board, MoveList};

pub fn generate_queen_pseudolegals(b: &Board, for_piece_at_index: u8, piece: &Piece) -> MoveList {
    let mut moves: MoveList = MoveList::new();
    moves.extend(generate_rook_pseudolegals(b, for_piece_at_index, piece));
    moves.extend(generate_bishop_pseudolegals(b, for_piece_at_index, piece));
    return moves
}