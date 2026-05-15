use crossterm::{execute, cursor};
use crossterm::event::{self, poll, Event, KeyCode};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use crossterm::terminal::{Clear, ClearType};
use std::time::Duration;
use std::io::{Result, stdout};
use rand;

const HEIGHT: i32 = 15;
const WIDTH: i32 = 15;

struct State {
    snake: Vec<(i32, i32)>,
    food: (i32, i32),
    alive: bool
}

fn update(state: State, dir: (i32, i32)) -> State {
    let nhead = (state.snake[0].0 + dir.0, state.snake[0].1 + dir.1);
    let food_eaten = nhead.0 == state.food.0 && nhead.1 == state.food.1;
    let growth: Option<(i32, i32)> = if food_eaten { Some(state.snake[state.snake.len() - 1]) } else { None };
    let ns: Vec<(i32, i32)> = std::iter::once(nhead)
        .chain(state.snake[..state.snake.len() - 1].iter().cloned())
        .chain(growth)
        .collect();
    let nf = if food_eaten { calc_food(&state) } else { state.food };
    let a = (nhead.0 < WIDTH && nhead.0 > -1) && (nhead.1 < HEIGHT && nhead.1 > -1) && 
            (!ns[1..].contains(&nhead)) && (ns.len() != (WIDTH * HEIGHT) as usize);

    State {
        snake: ns,
        food: nf,
        alive: a
    }
}

fn calc_food(state: &State) -> (i32, i32) {
    let mut new_food = (rand::random_range(0..WIDTH), rand::random_range(0..HEIGHT));
    while state.snake.contains(&new_food) {
        new_food = (rand::random_range(0..WIDTH), rand::random_range(0..HEIGHT));
    }
    new_food
}

fn render(state: &State) {
    // move cursor
    let _ = execute!(
        stdout(),
        cursor::MoveTo(0, 0)
    );

    let mut output = "".to_string();
    output.push_str(&format!("\r\nFruits: {}\r\n", state.snake.len() - 1));

    let mut grid = [[' '; WIDTH as usize]; HEIGHT as usize];

    // render snake
    grid[state.snake[0].1 as usize][state.snake[0].0 as usize] = '8';

    for pos in &state.snake[1..] {
        grid[pos.1 as usize][pos.0 as usize] = 'X';
    }
    
    // food
    grid[state.food.1 as usize][state.food.0 as usize] = 'O';

    // build output w/borders
    output.push_str(&format!("{}\r\n", "# ".repeat((WIDTH + 1) as usize)));

    for row in grid {
        output.push('#');
        for x in &(row[..row.len() - 1]) {
            output.push(*x);
            output.push(' ');
        }
        output.push(row[row.len() - 1]);
        output.push_str("#\r\n");
    }

    output.push_str(&format!("{}\r\n", "# ".repeat((WIDTH + 1) as usize)));
    
    print!("{}", output);
}

fn game_over(state: State) {
    print!("Game over!\r\n");
    print!("Score: {}\r\n", state.snake.len() - 1);
}

fn main() -> Result<()> {
    let mut game = State {
        snake: vec![(WIDTH / 2, HEIGHT / 2)],
        food: (rand::random_range(0..WIDTH), rand::random_range(0..HEIGHT)),
        alive: true
    };

    let mut new_dir = (0, 0);

    enable_raw_mode()?;

    let _ = execute!(
        stdout(), 
        Clear(ClearType::All), 
        cursor::MoveTo(0, 0),
        cursor::Hide
    );

    loop {
        if poll(Duration::from_millis(150))? {
            if let Event::Key(key) = event::read() ? {
                let current_dir = new_dir;
                match key.code {
                    KeyCode::Char('w') => new_dir = if current_dir != (0, 1) { (0, -1) } else { current_dir },
                    KeyCode::Char('a') => new_dir = if current_dir != (1, 0) { (-1, 0) } else { current_dir },
                    KeyCode::Char('s') => new_dir = if current_dir != (0, -1) { (0, 1) } else { current_dir },
                    KeyCode::Char('d') => new_dir = if current_dir != (-1, 0) { (1, 0) } else { current_dir },
                    KeyCode::Char('q') => break,
                    _ => {}
                }
            }
        }

        game = update(game, new_dir);

        if !game.alive {
            break;
        }

        render(&game);
    }
    
    disable_raw_mode()?;
    game_over(game);

    let _ = execute!(
        stdout(), 
        cursor::Show
    );

    Ok(())
}
