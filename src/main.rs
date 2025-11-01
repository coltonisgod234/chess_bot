pub mod chesslib;

pub fn main() {
    print!("\x1bc");
    let mut b = chesslib::Board::startpos();
    // let moves = chesslib::movegen::generate_pseudolegal_moves(&mut b);
    // let moves = chesslib::movegen::rook::generate_rook_pseudolegals(&b, 7, &b.pieces[7].unwrap());
    // let moves = chesslib::movegen::pawn::gen_pawn_moves(&b, 8, &b.pieces[8].unwrap());
    let moves = chesslib::movegen::generate_legal_moves(&mut b, chesslib::Colour::White);

    println!("{:#?}", moves);
    println!("{}\n", b);
    b.apply_move(moves[0]);
    println!("{}\n", b);
}