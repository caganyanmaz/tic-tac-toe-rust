const SIZE: usize = 3;

fn main() {
    let board = [[' ', 'X', ' '], [' ', ' ', ' '], [' ', ' ', ' ']];
    printBoard(board);
}

fn printBoard(board: [[char; SIZE]; SIZE]) {
    for i in 0..SIZE-1 {
        printRow(board[i]);
        printSeparator();
    }
    printRow(board[SIZE-1]);
}

fn printRow(row: [char; SIZE]) {
    for j in 0..SIZE-1 {
        print!("{}|", row[j]);
    }
    print!("{}", row[SIZE-1]);
    println!("");
}

fn printSeparator() {
    for j in 0..(2*SIZE) {
        print!("-");
    }
    println!();
}
