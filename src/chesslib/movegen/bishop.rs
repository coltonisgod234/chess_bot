use super::{Board, Move, MoveFlags, Colour, Piece, MoveList, is_on_edge_of_board};

#[inline(always)]
pub fn gen_diagonal(b: &Board, off: isize, start: isize, for_colour: Colour) -> MoveList {
    let mut checking = start;
    let mut moves: MoveList = MoveList::new();

    // left-up
    while !is_on_edge_of_board(checking as usize) {
        // skip null moves
        if start == checking {
            checking -= 8;
            continue;
        }

        // capture handling: if it's a friendly piece (same colour) then don't include the capturing move, just treat it as a blocker
        if let Some(p) = b.pieces[checking as usize] {
            // friendly piece is a blocker
            if p.colour == for_colour {
                break;
            }

            // otherwise include capturing moves by going to the next pos
        }

        // bishops can't promote and can't do anything weird enough to warrant flags, so we just leave those alone.
        moves.push(Move {
            from: start as u8,
            to: checking as u8,
            promotion: None,
            flags: MoveFlags::empty()
        });

        checking += off;
    }

    return moves
}

#[inline(always)]
pub fn gen_sliding_direction_bishoplike(b: &Board, start: isize, for_colour: Colour) -> MoveList {
    let mut moves: MoveList = MoveList::new();

    // FIXME: make this faster
    moves.extend(gen_diagonal(b, super::UP_LEFT_DIR, start, for_colour));
    moves.extend(gen_diagonal(b, super::UP_RIGHT_DIR, start, for_colour));
    moves.extend(gen_diagonal(b, super::DOWN_LEFT_DIR, start, for_colour));
    moves.extend(gen_diagonal(b, super::DOWN_RIGHT_DIR, start, for_colour));

    return moves
}

#[inline(always)]
pub fn generate_bishop_pseudolegals(b: &Board, for_piece_at_index: u8, piece: &Piece) -> MoveList  {
    let for_colour = piece.colour;

    // Colton says: remember this!
    //   add/sub 8 to move between ranks
    //   add/sub 1 to move between files
    let moves: MoveList = gen_sliding_direction_bishoplike(b, for_piece_at_index as isize, for_colour);

    return moves
}
