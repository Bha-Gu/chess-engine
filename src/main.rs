mod board_chess;
use board_chess::Game;

fn main() {
    let game = Game::from_fen("rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2");
    if let Some(game) = game {
        println!("{game}");
    }
    println!("\n\n{:?}", game.map(|g| g.to_fen()))
}
