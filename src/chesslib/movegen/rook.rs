use super::{Board, Move, MoveFlags, Colour, MoveList, Piece, is_on_a_file, is_on_h_file};

#[inline(always)]
pub fn gen_sliding_direction_rooklike(b: &Board, start: isize, for_colour: Colour) -> MoveList {
    let mut moves: MoveList = MoveList::new();
    let mut checking: isize = start;

    // up
    while checking < 56 {  // 56 is our last rank
        // skip null moves
        if start == checking {
            checking += 8;
            continue;
        }

        if let Some(p) = b.pieces[checking as usize] {
            if p.colour == for_colour {  // friendly piece, no capture
                break;
            }

            // if this is an enemy piece, we do add the move that allows you to capture, which is down below
        }

        moves.push(Move {
            from: start as u8,
            to: checking as u8,
            promotion: None,
            flags: MoveFlags::empty()
        });
        checking += 8;  // next rank
    }

    // down
    checking = start;
    while checking > 7 {
        // skip null moves
        if start == checking {
            checking -= 8;
            continue;
        }

        if let Some(p) = b.pieces[checking as usize] {
            if p.colour == for_colour {  // friendly piece, no capture
                break;
            }
        }

        moves.push(Move {
            from: start as u8,
            to: checking as u8,
            promotion: None,
            flags: MoveFlags::empty()
        });
        checking -= 8;  // next rank
    }

    // left
    checking = start;
    while !is_on_a_file(checking as usize) {
        // skip null moves
        if start == checking {
            checking -= 1;
            continue;
        }

        if let Some(p) = b.pieces[checking as usize] {
            if p.colour == for_colour {  // friendly piece, no capture
                break;
            }
        }

        moves.push(Move {
            from: start as u8,
            to: checking as u8,
            promotion: None,
            flags: MoveFlags::empty()
        });
        checking -= 1;  // next file
    }


    // right
    checking = start;
    while !is_on_h_file(checking as usize) {
        // skip null moves
        if start == checking {
            checking += 1;
            continue;
        }

        if let Some(p) = b.pieces[checking as usize] {
            if p.colour == for_colour {  // friendly piece, no capture
                break;
            }
        }

        moves.push(Move {
            from: start as u8,
            to: checking as u8,
            promotion: None,
            flags: MoveFlags::empty()
        });
        checking += 1;  // next file
    }

    return moves
}

#[inline(always)]
pub fn generate_rook_pseudolegals(b: &Board, for_piece_at_index: u8, piece: &Piece) -> MoveList  {
    // let piece = b.pieces[for_piece_at_index as usize].unwrap();
    let for_colour = piece.colour;

    // Colton says: remember this!
    //   add/sub 8 to move between ranks
    //   add/sub 1 to move between files
    let moves: MoveList = gen_sliding_direction_rooklike(b, for_piece_at_index as isize, for_colour);

    return moves
}