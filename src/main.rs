use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    Terminal, backend::CrosstermBackend, buffer::Buffer, layout::Rect, style::Color::{self, White}, widgets::{Block, Borders, Widget},
};
use rand::{Rng};
use std::{io::{self}};


struct App {
    x: i16,
    y: i16,
    exit: bool,
    zdi: Vec<(i16, i16, char)>,
    last_input: u8,
    active:bool,
    posun:i16,
    poloha: i16,
}

struct MovableChar {
    x: i16,
    y: i16,
    sirka: i16,
    vyska: i16,
    door: (bool, bool, bool, bool),
    hall_len: (i16, i16, i16, i16),
    door_use: (bool, bool, bool, bool),
    enemy:(i16, i16, char)
}

impl MovableChar {
    // (x1, y1, x2, y2) včetně chodeb u existujících dveří
    fn bounds(&self) -> (i16, i16, i16, i16) {
        let x1 = self.x - if self.door.3 { self.hall_len.3 } else { 0 };
        let x2 = self.x + self.sirka + if self.door.1 { self.hall_len.1 } else { 0 };
        let y1 = self.y - if self.door.0 { self.hall_len.0 } else { 0 };
        let y2 = self.y + self.vyska + if self.door.2 { self.hall_len.2 } else { 0 };
        (x1, y1, x2, y2)
    }
}


impl App {
    fn zapis(&self, mov: &MovableChar) -> Vec<(i16, i16, char)> {
        let mut v: Vec<(i16, i16, char)> = Vec::new();
        if mov.enemy.2 =='Z' {
            v.push((mov.enemy.0 + self.x, mov.enemy.1 + self.y, mov.enemy.2));
        }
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
    }
}

impl<'a> Widget for &'a App {
    fn render(self, area: Rect, buf: &mut Buffer) {
            if self.active {
                if self.last_input == 1 {
                    let x = self.posun + area.x as i16;
                    let y = self.poloha + area.y as i16;
                    buf[(x as u16, y as u16)]
                        .set_char('o')
                        .set_fg(White);

                }
                if self.last_input == 3 {
                    let x = self.posun + area.x as i16;
                    let y = self.poloha + area.y as i16;
                    buf[(x as u16, y as u16)]
                        .set_char('o')
                        .set_fg(White);

                }
                if self.last_input == 0 {
                    let x = self.poloha + area.x as i16;
                    let y = self.posun + area.y as i16;
                    buf[(x as u16, y as u16)]
                        .set_char('o')
                        .set_fg(Color::White);
                }
                if self.last_input == 2 {
                    let x = self.poloha + area.x as i16;
                    let y = self.posun + area.y as i16;
                    buf[(x as u16, y as u16)]
                        .set_char('o')
                        .set_fg(Color::White);
                }
            }
        for &(x, y, ch) in &self.zdi {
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

        }
            if 106 < area.right() && 23 < area.bottom() {
                buf[(106, 23)]
                    .set_char('X')
                    .set_fg(White);
            }


    }
}

fn main() -> Result<(), io::Error> {
    let mut  counter:u16 = 0;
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
        enemy:(7,5,'#')
    }];
    let mut pokusy = 0;
    while struktury.len() < 50 && pokusy < 500 {
        pokusy += 1;
        if let Some(nova) = gen_a_check(&mut struktury) {
            struktury.push(nova);
        }

    }
    for s in struktury.iter_mut() {
    if !s.door_use.0 { s.door.0 = false; }
    if !s.door_use.1 { s.door.1 = false; }
    if !s.door_use.2 { s.door.2 = false; }
    if !s.door_use.3 { s.door.3 = false; }
}
    let mut app = App { x: 95, y: 19, exit: false, zdi: Vec::new() , last_input:0, active:false,posun:0, poloha:0};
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

            let inner_area = block.inner(size);
            f.render_widget(block, size);
            f.render_widget(&app, inner_area);
        })?;
        // if counter == 0 {
        //     if app.last_input == 0 {
        //         if app.posun > 1 && !app.zdi.contains(&(106,app.posun - 1, '#')) {
        //             app.posun = app.posun - 1;
        //             counter = 10
        //         }
        //         else {
        //             app.active = false;
        //         }
        //     }
        //     else if app.last_input == 1 {
        //         if app.posun < 40 && !app.zdi.contains(&(app.posun + 1,23,'#')) {
        //             app.posun = app.posun + 1;
        //             counter = 10
        //         }
        //         else {
        //             app.active = false;
        //         }
        //     }
        //     else if app.last_input == 2 {
        //         if app.posun < 43 && !app.zdi.contains(&(106,app.posun + 1, '#')) {
        //             app.posun = app.posun + 1;
        //             counter = 10
        //         }
        //         else {
        //             app.active = false;
        //         }
        //     }
        //     else if app.last_input == 3 {
        //         if app.posun > 1 && !app.zdi.contains(&(app.posun - 1,23,'#')) {
        //             app.posun = app.posun - 1;
        //             counter = 10
        //         }
        //         else {
        //             app.active = false;
        //         }
        //     }
        // }
        // else {
        //     counter = counter -1;
        // }
        if event::poll(std::time::Duration::from_millis(16))? {
            counterr(&mut counter, &mut app);
            if let Event::Key(key) = event::read()? {

                match key.code {
                    KeyCode::Char('q') => app.exit = true,
                    KeyCode::Char('a') => {
                        if !app.zdi.contains(&(104, 22, '#')) {
                            app.x = app.x.saturating_add(1);
                            if app.last_input == 0 || app.last_input == 2 {
                                app.poloha = app.poloha + 1
                            }
                        }
                    }
                    KeyCode::Char('d') => {
                        if !app.zdi.contains(&(106, 22, '#')) {
                            app.x = app.x.saturating_sub(1);
                            if app.last_input == 0 || app.last_input == 2 {
                                app.poloha = app.poloha - 1
                            }

                        }
                    }
                    KeyCode::Char('w') => {
                        if !app.zdi.contains(&(105, 21, '#')) {
                            app.y = app.y.saturating_add(1);
                            if app.last_input == 1 || app.last_input == 3 {
                                app.poloha = app.poloha + 1
                            }

                        }
                    }
                    KeyCode::Char('s') => {
                        if !app.zdi.contains(&(105, 23, '#')) {
                            app.y = app.y.saturating_sub(1);
                            if app.last_input == 1 || app.last_input == 3 {
                                app.poloha = app.poloha - 1
                            }

                        }
                    }
                    KeyCode::Up => {
                        if !app.active {
                            app.last_input = 0;
                            app.active = true;
                            counter = 10;
                            app.posun = 22;
                            app.poloha = 105
                        }
                    }

                    KeyCode::Down => {
                        if !app.active {
                            app.last_input = 2;
                            app.active = true;
                            counter = 10;
                            app.posun = 24;
                            app.poloha = 105
                        }
                    }

                    KeyCode::Left => {
                        if !app.active {
                            app.last_input = 3;
                            app.active = true;
                            counter = 10;
                            app.posun = 105;
                            app.poloha = 22
                        }
                    }

                    KeyCode::Right => {
                        if !app.active {
                            app.last_input = 1;
                            app.active = true;
                            counter = 10;
                            app.posun = 107;
                            app.poloha = 22
                        }
                    }

                    _ => {}
                }
            }

        }
        counterr(&mut counter, &mut app)
        
    }

    crossterm::terminal::disable_raw_mode()?;
    crossterm::execute!(
        terminal.backend_mut(),
        crossterm::terminal::LeaveAlternateScreen
    )?;
    terminal.show_cursor()?;

    Ok(())

}

fn gen_a_check(apk: &mut Vec<MovableChar>) -> Option<MovableChar> {         // apk je kvuji me debilite spatne apk ma znamenat celkove struktury apk nema VUBEC nic spolecneho s app structem
    let mut rng = rand::thread_rng();
    let vyska: i16 = rng.gen_range(7..=30);
    let sirka: i16 = rng.gen_range(9..=60);

    let r = |rng: &mut rand::rngs::ThreadRng| rng.gen_bool(0.5);

    for i in 0..apk.len() {
        let (px, py, ps, pv) = (apk[i].x, apk[i].y, apk[i].sirka, apk[i].vyska);
        let door = apk[i].door;
        let door_use = apk[i].door_use;
        let hl = apk[i].hall_len;

        // nahoru
        if door.0 && !door_use.0 {
            let x = px + ps / 2 - sirka / 2;
            let y = py - hl.0 - vyska;
            let nova = MovableChar {
                x: x,
                y: y,
                sirka, vyska,
                door: (r(&mut rng), r(&mut rng), true, r(&mut rng)),
                hall_len: (rng.gen_range(5..=40), rng.gen_range(5..=40), 0, rng.gen_range(5..=40)),
                door_use: (false, false, true, false),
                enemy:gen_en(&x, &y, &vyska, &sirka)
            };
            if !apk.iter().any(|o| kolize(o, &nova)) {
                apk[i].door_use.0 = true;
                return Some(nova);
            }
        }
        // doprava
        if door.1 && !door_use.1 {
            let x = px + ps + hl.1;
            let y = py + pv / 2 - vyska / 2;
            let nova = MovableChar {
                x: x,
                y: y,
                sirka, vyska,
                door: (r(&mut rng), r(&mut rng), r(&mut rng), true),
                hall_len: (rng.gen_range(5..=40), rng.gen_range(5..=40), rng.gen_range(5..=40), 0),
                door_use: (false, false, false, true),
                enemy:gen_en(&x, &y, &vyska, &sirka)
            };
            if !apk.iter().any(|o| kolize(o, &nova)) {
                apk[i].door_use.1 = true;
                return Some(nova);
            }
        }
        // dolů
        if door.2 && !door_use.2 {
            let x = px + ps / 2 - sirka / 2;
            let y = py + pv + hl.2;
            let nova = MovableChar {
                x: x,
                y: y,
                sirka, vyska,
                door: (true, r(&mut rng), r(&mut rng), r(&mut rng)),
                hall_len: (0, rng.gen_range(5..=40), rng.gen_range(5..=40), rng.gen_range(5..=40)),
                door_use: (true, false, false, false),
                enemy: gen_en(&x, &y, &vyska, &sirka)
            };
            if !apk.iter().any(|o| kolize(o, &nova)) {
                apk[i].door_use.2 = true;
                return Some(nova);
            }
        }
        // doleva
        if door.3 && !door_use.3 {
            let x = px - hl.3 - sirka;
            let y = py + pv / 2 - vyska / 2;
            let nova = MovableChar {
                x: x,
                y: y,
                sirka, vyska,
                door: (r(&mut rng), true, r(&mut rng), r(&mut rng)),
                hall_len: (rng.gen_range(5..=40), 0, rng.gen_range(5..=40), rng.gen_range(5..=40)),
                door_use: (false, true, false, false),
                enemy: gen_en(&x, &y, &vyska, &sirka)
            };
            if !apk.iter().any(|o| kolize(o, &nova)) {
                apk[i].door_use.3 = true;
                return Some(nova);
            }
        }
    }
    None
}
fn kolize(a: &MovableChar, b: &MovableChar) -> bool {
    let (ax1, ay1, ax2, ay2) = a.bounds();
    let (bx1, by1, bx2, by2) = b.bounds();
    ax1 < bx2 && bx1 < ax2 && ay1 < by2 && by1 < ay2
}
fn gen_en(x: &i16,y: &i16, v: &i16, s: &i16) -> (i16, i16, char) {
    let n_x = x + s - 1;
    let n_y = y + v - 1;
    let spawn: bool = rand::random();
    if spawn {
        return (rand::thread_rng().gen_range(x + 1..=n_x),rand::thread_rng().gen_range(y + 1..=n_y), 'Z')
    }
    else {
        return (0,0,'P');
    }

}
fn counterr(counter: &mut u16, app: &mut App ) {
    if *counter == 0 {
        if app.last_input == 0 {
            if app.posun > 1 && !app.zdi.contains(&(106,app.posun - 1, '#')) {
                app.posun = app.posun - 1;
                *counter = 10
            }
            else {
                app.active = false;
            }
        }
        else if app.last_input == 1 {
            if app.posun < 40 && !app.zdi.contains(&(app.posun + 1,23,'#')) {
                app.posun = app.posun + 1;
                *counter = 10
            }
            else {
                app.active = false;
            }
        }
        else if app.last_input == 2 {
            if app.posun < 43 && !app.zdi.contains(&(106,app.posun + 1, '#')) {
                app.posun = app.posun + 1;
                *counter = 10
            }
            else {
                app.active = false;
            }
        }
        else if app.last_input == 3 {
            if app.posun > 1 && !app.zdi.contains(&(app.posun - 1,23,'#')) {
                app.posun = app.posun - 1;
                *counter = 10
            }
            else {
                app.active = false;
            }
        }
    }
    else {
        *counter = *counter - 1;
        }
}