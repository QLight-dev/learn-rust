enum CombatEvent {
    Kill(String),            // Who did player kill?
    Assist(String, String),  // Who did player kill? who finished it off?
    Die(String),             // Who killed player?
    TakeDamage(String, i32), // Who dealt damage? How much damage?
    DealDamage(String, i32), // Who did player deal damage on? How much damage?
}

fn main() {}
