use super::{Board, Piece, MoveList, Move, MoveFlags};

// fucking actual magic
const KNIGHT_DIRS: [isize; 8] = [15, 17, 6, 10, -15, -17, -6, -10];

pub fn generate_knight_pseudolegals(b: &Board, for_piece_at_index: u8, original_piece: &Piece) -> MoveList {
    let checking: isize = for_piece_at_index as isize;
    let mut moves: MoveList = MoveList::new();

    for &offset in &KNIGHT_DIRS {
        let target: isize = checking + offset;

        // skip if off-board
        if target < 0 || target >= 64 {
            continue;
        }

        // handle captures / empty squares
        if let Some(p) = b.pieces[target as usize] {
            if p.colour == original_piece.colour {
                continue;
            }
        }

        moves.push(Move {
            from: checking as u8,
            to: target as u8,
            promotion: None,
            flags: MoveFlags::empty(),
        });
    }

    return moves
}
