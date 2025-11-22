use std::io;
use std::io::Write; // <--- bring flush() into scope


const SIZE: usize = 3;



fn main() {
    let mut board = [[' ', ' ', ' '], [' ', ' ', ' '], [' ', ' ', ' ']];
    let turns = ['X', 'O'];
    let mut turn_counter: usize= 0;
    while !is_over(board, turn_counter) {
        print_board(board);
        println!("{}'s turn!", turns[turn_counter%2]);
        let (i, j) = get_user_position(board);
        board[i][j] = turns[(turn_counter)%2];
        turn_counter += 1;
    }
    print_board(board);
    match get_winner(board) {
        'X' => println!("X won!"),
        'O' => println!("O won!"),
        ' ' => println!("Draw!"),
        _   => println!("ERR!")
    }
}



fn is_over(board: [[char; SIZE]; SIZE], turn_counter: usize) -> bool {
    let winner = get_winner(board);
    return winner != ' ' || turn_counter >= SIZE * SIZE;
}

fn get_winner(board: [[char; SIZE]; SIZE]) -> char {
    for i in 0..SIZE {
        let row_winner = get_row_winner(i, board);
        if row_winner != ' ' {
            return row_winner;
        }
    }
    for j in 0..SIZE {
        let col_winner = get_col_winner(j, board);
        if col_winner != ' ' {
            return col_winner;
        }
    }
    return get_diag_winner(board);
}

fn get_row_winner(i: usize, board: [[char; SIZE]; SIZE]) -> char {
    for j in 0..(SIZE-1) {
        if board[i][j] != board[i][j+1] {
            return ' ';
        }
    }
    return board[i][0];
}

fn get_col_winner(j: usize, board: [[char; SIZE]; SIZE]) -> char {
    for i in 0..(SIZE-1) {
        if board[i][j] != board[i+1][j] {
            return ' ';
        }
    }
    return board[0][j];
}

fn get_diag_winner(board: [[char; SIZE]; SIZE]) -> char {
    let mut has_winner: bool = true;
    for i in 0..(SIZE-1) {
        if board[i][i] != board[i+1][i+1] {
            has_winner = false;
            break;
        }
    }
    if has_winner {
        return board[0][0];
    }
    for i in 0..(SIZE-1) {
        if board[i][SIZE-1-i] != board[i+1][SIZE-2-i] {
            return ' ';
        }
    }
    return board[0][SIZE-1];
}

fn get_user_position(board: [[char; SIZE]; SIZE]) -> (usize, usize) {
    loop {
        print!("Enter a position (i.e. A1): ");
        io::stdout().flush().unwrap();
        let mut text = String::new();

        io::stdin().read_line(&mut text).expect("Error getting guess");
        let text_vec : Vec<char> = text.chars().collect();
        if text_vec.len() >= 2 && ['A', 'B', 'C'].contains(&text_vec[0]) && ['1', '2', '3'].contains(&text_vec[1]) && board[text_vec[0] as usize - 'A' as usize][text_vec[1] as usize - '1' as usize] == ' ' {
            return (text_vec[0] as usize - 'A' as usize, text_vec[1] as usize - '1' as usize); 
        }
        println!("Please enter a valid position!");
    }
}

fn print_board(board: [[char; SIZE]; SIZE]) {
    for i in 0..SIZE-1 {
        print_row(board[i]);
        print_separator();
    }
    print_row(board[SIZE-1]);
}

fn print_row(row: [char; SIZE]) {
    for j in 0..SIZE-1 {
        print!("{}|", row[j]);
    }
    print!("{}", row[SIZE-1]);
    println!("");
}

fn print_separator() {
    for _ in 0..(2*SIZE) {
        print!("-");
    }
    println!();
}

