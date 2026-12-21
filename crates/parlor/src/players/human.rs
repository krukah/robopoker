use crate::*;
use dialoguer::Input;
use dialoguer::Select;
use kicker::*;
use pokerkit::Chips;
use std::io::Write;

#[derive(Debug, Default)]
pub struct Human;

#[async_trait::async_trait]
impl Player for Human {
    async fn decide(&mut self, recall: &Witness) -> Action {
        let game = recall.head();
        let actions = game.legal();
        let labels = actions.iter().map(Action::label).collect::<Vec<_>>();
        let choice = Self::selection(&labels, &game);
        Self::resolve(&actions[choice], &game)
    }

    async fn notify(&mut self, event: &Event) {
        let written = match event {
            Event::Decision(recall) => writeln!(std::io::stdout().lock(), "{recall}"),
            Event::Action(action) => writeln!(std::io::stdout().lock(), "{action}"),
            Event::Disconnect(pos) => writeln!(std::io::stdout().lock(), "P{pos}: disconnected"),
        };
        if let Err(e) = written {
            tracing::warn!(error = %e, "failed to write event to stdout");
        }
    }
}

impl Human {
    fn selection(labels: &[&str], game: &Game) -> usize {
        Select::new()
            .with_prompt(format!("{game}"))
            .report(false)
            .items(labels)
            .default(0)
            .interact()
            .unwrap()
    }

    fn resolve(action: &Action, game: &Game) -> Action {
        match action {
            Action::Raise(_) => Self::sizing(game),
            action => *action,
        }
    }

    fn sizing(game: &Game) -> Action {
        let min = game.to_raise();
        let max = game.to_shove();
        let bet = Input::new()
            .with_prompt(format!("Raise [{min}-{max}]"))
            .validate_with(|i: &String| -> Result<(), String> {
                let input = i
                    .parse::<Chips>()
                    .map_err(|_| String::from("Enter a positive integer"))?;
                if input < min {
                    return Err(format!("Minimum raise is {min}"));
                }
                if input > max {
                    return Err(format!("Maximum raise is {max}"));
                }
                Ok(())
            })
            .report(false)
            .interact()
            .unwrap()
            .parse::<Chips>()
            .unwrap();
        if bet == max { Action::Shove(max) } else { Action::Raise(bet) }
    }
}
