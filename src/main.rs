enum CombatEvent {
    Kill(String),            // Who did player kill?
    Assist(String, String),  // Who did player kill? who finished it off?
    Die(String),             // Who killed player?
    TakeDamage(String, i32), // Who dealt damage? How much damage?
    DealDamage(String, i32), // Who did player deal damage on? How much damage?
}

fn convert_event_to_points(event: CombatEvent) -> i32 {
    match event {
        CombatEvent::Kill(_) => 100,
        CombatEvent::Assist(_, _) => 25,
        CombatEvent::Die(_) => -100,
        CombatEvent::TakeDamage(_, amount) => -amount,
        CombatEvent::DealDamage(_, amount) => amount,
    }
}

fn main() {}
