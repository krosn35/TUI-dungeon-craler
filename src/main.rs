use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    Terminal, backend::CrosstermBackend, buffer::Buffer, layout::Rect, style::Color::{self, White}, widgets::{Block, Borders, Widget},
};
use rand::Rng;
use std::{io::{self}};

/*
struct struktury {
    vyska : i16,
    sirka : i16,
    spacing : i16,
    entry : u8,
    path: String,

}
    */

struct App {
    x: i16,
    y: i16,
    exit: bool,
    zdi: Vec<(i16, i16, char)>,
}

struct MovableChar {
    x: i16,
    y: i16,
    sirka: i16,
    vyska: i16,
    door: (bool, bool, bool, bool),
    hall_len: (i16, i16, i16, i16),
    door_use: (bool, bool, bool, bool),
}

impl App {
    fn zapis(&self, mov: &MovableChar) -> Vec<(i16, i16, char)> {
        let mut v: Vec<(i16, i16, char)> = Vec::new();
        if mov.door.0 {
            for i in 1..((mov.sirka / 2) - 1) {
                if i + self.x + mov.x > 0 && self.y + mov.y > 0 {
                    v.push((i + self.x + mov.x, self.y + mov.y, '#'))
                }
            }
            for i in ((mov.sirka / 2) + 2)..mov.sirka {
                if i + self.x + mov.x > 0 && self.y + mov.y > 0 {
                    v.push((i + self.x + mov.x, self.y + mov.y, '#'))
                }
            }
            for i in 1..mov.hall_len.0 {
                if (mov.sirka / 2) - 2 + mov.x + self.x > 0 && self.y + mov.y - i > 0 {
                    v.push(((mov.sirka / 2) - 2 + mov.x + self.x, self.y + mov.y - i, '#'));
                    v.push(((mov.sirka / 2) + 2 + mov.x + self.x, self.y + mov.y - i, '#'))
                }
            }
        } else {
            for i in 1..mov.sirka {
                if i + self.x + mov.x > 0 && self.y + mov.y > 0 {
                    v.push((i + self.x + mov.x, self.y + mov.y, '#'))
                }
            }
        }
        if mov.door.1 {
            for i in 0..(mov.vyska / 2) {
                v.push((mov.sirka + self.x + mov.x, i + self.y + mov.y, '#'));
            }
            for i in ((mov.vyska / 2) + 2)..mov.vyska {
                v.push((mov.sirka + self.x + mov.x, i + self.y + mov.y, '#'));
            }
            for i in 1..mov.hall_len.1 {
                v.push((mov.sirka + self.x + mov.x + i, (mov.vyska / 2 - 1) + mov.y + self.y, '#'));
                v.push((mov.sirka + self.x + mov.x + i, (mov.vyska / 2) + mov.y + self.y + 2, '#'));
            }
        } else {
            for i in 0..mov.vyska {
                v.push((mov.sirka + self.x + mov.x, i + self.y + mov.y, '#'));
            }
        }
        if mov.door.2 {
            for i in 1..((mov.sirka / 2) - 1) {
                v.push((i + mov.x + self.x, self.y + mov.y + mov.vyska, '#'));
            }
            for i in ((mov.sirka / 2) + 2)..mov.sirka {
                v.push((i + mov.x + self.x, self.y + mov.y + mov.vyska, '#'));
            }
            for i in 1..mov.hall_len.2 {
                v.push(((mov.sirka / 2) - 2 + mov.x + self.x, self.y + mov.y + i + mov.vyska, '#'));
                v.push(((mov.sirka / 2) + 2 + mov.x + self.x, self.y + mov.y + i + mov.vyska, '#'));
            }
        } else {
            for i in 0..mov.sirka + 1 {
                v.push((i + self.x + mov.x, mov.vyska + self.y + mov.y, '#'));
            }
        }
        if mov.door.3 {
            for i in 0..(mov.vyska / 2) {
                v.push((self.x + mov.x, i + self.y + mov.y, '#'));
            }
            for i in ((mov.vyska / 2) + 2)..mov.vyska {
                v.push((self.x + mov.x, i + self.y + mov.y, '#'));
            }
            for i in 1..mov.hall_len.3 {
                v.push((self.x + mov.x - i, (mov.vyska / 2 - 1) + mov.y + self.y, '#'));
                v.push((self.x + mov.x - i, (mov.vyska / 2) + mov.y + self.y + 2, '#'));
            }
        } else {
            for i in 0..mov.vyska {
                v.push((self.x + mov.x, i + self.y + mov.y, '#'));
            }
        }

        return v;

        // for i in 1..mov.sirka {
        //     v.push((i + self.x + mov.x, self.y + mov.y, '#'));          //radky
        //     v.push((i + self.x + mov.x, mov.vyska + self.y + mov.y, '#'));
        // }
        // for i in 0..mov.vyska + 1  {
        //     v.push((self.x + mov.x, i + self.y + mov.y, '#'));          //sloupce
        //     v.push((mov.sirka + self.x + mov.x, i + self.y + mov.y, '#'));
        // }
        // return v;
    }
}

impl<'a> Widget for &'a App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        for &(x, y, ch) in &self.zdi {
            // ratatui používá u16, takže záporné souřadnice (mimo obrazovku) přeskočíme
            if x < 0 || y < 0 {
                continue;
            }
            let target_x = area.x + x as u16;
            let target_y = area.y + y as u16;

            if target_x < area.right() && target_y < area.bottom() {
                buf[(target_x, target_y)]
                    .set_char(ch)
                    .set_fg(Color::White);
            }
            if 106 < area.right() && 23 < area.bottom() {
                buf[(106, 23)]
                    .set_char('X')
                    .set_fg(White);
            }
        }
    }
}

fn main() -> Result<(), io::Error> {

    crossterm::terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    crossterm::execute!(stdout, crossterm::terminal::EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut struktury: Vec<MovableChar> = vec![MovableChar {
        x: 0,
        y: 0,
        sirka: 21,
        vyska: 7,
        door: (true, false, false, false),
        hall_len: (rand::thread_rng().gen_range(5..=40), rand::thread_rng().gen_range(5..=40), rand::thread_rng().gen_range(5..=40), 0),
        door_use: (false, false, false, false),
    }];
    for _i in 0..5 {
        let nova = gen_a_check(&struktury);
        struktury.push(nova);
    }
    let mut app = App { x: 95, y: 19, exit: false, zdi: Vec::new() };
    while !app.exit {
            app.zdi.clear();
        for s in &struktury {
            let body = app.zapis(s);
            app.zdi.extend(body);
        }
        terminal.draw(|f| {
            let size = f.area();
            let block = Block::default()
                .title(" Pohyb X (šipky, Q pro ukončení) ")
                .borders(Borders::ALL);
            
            //for i in 0..struktury.len() {
            //    let body = app.zapis(&struktury[i]);
            //    let mut cele = Vec::new();
            //    let mut mezi = Vec::new();
            //    for y in 0..body.len() {
            //        mezi.push(body[y]);
            //    }
            //    for j in 0..mezi.len() {
            //        cele.push(mezi[j]);
            //    }
            //    app.zdi = cele
            //}

            let inner_area = block.inner(size);
            f.render_widget(block, size);
            f.render_widget(&app, inner_area);
        })?;

        if event::poll(std::time::Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => app.exit = true,
                    KeyCode::Left => {
                        if !app.zdi.contains(&(104, 22, '#')) {
                            app.x = app.x.saturating_add(1)
                        }
                    }
                    KeyCode::Right => {
                        if !app.zdi.contains(&(106, 22, '#')) {
                            app.x = app.x.saturating_sub(1)
                        }
                    }
                    KeyCode::Up => {
                        app.y = if !app.zdi.contains(&(105, 21, '#')) {
                            app.y.saturating_add(1)
                        } else {
                            app.y
                        }
                    }
                    KeyCode::Down => {
                        if !app.zdi.contains(&(105, 23, '#')) {
                            app.y = app.y.saturating_sub(1);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    crossterm::terminal::disable_raw_mode()?;
    crossterm::execute!(
        terminal.backend_mut(),
        crossterm::terminal::LeaveAlternateScreen
    )?;
    terminal.show_cursor()?;

    Ok(())
}

fn gen_a_check(apk: &Vec<MovableChar>) -> MovableChar {
    let nahodna_vyska = rand::thread_rng().gen_range(1..=30);
    let nahodna_sirka = rand::thread_rng().gen_range(1..=60);

    let mut mov_y = 0;
    let mut mov_x = 0;

    for i in 0..apk.len() {
        if !apk[i].door_use.0 {
            mov_y = apk[i].y - apk[i].hall_len.0 - nahodna_vyska;
            mov_x = (apk[i].sirka / 2) - 1 - ((nahodna_sirka / 2) - 1);
        }
    
    }

    MovableChar {
        x: mov_x,
        y: mov_y,
        sirka: nahodna_sirka,
        vyska: nahodna_vyska,
        door: (rand::random(), rand::random(), true, rand::random()),
        hall_len: (
            rand::thread_rng().gen_range(5..=40),
            rand::thread_rng().gen_range(5..=40),
            0,
            rand::thread_rng().gen_range(5..=40),
        ),
        door_use: (false, false, true, false),
    }
}