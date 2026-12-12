// Defining an enum
enum JobTitles {
    // Enum variant represents year / month
    SummerIntern(i32),
    FallIntern(i32),
    JuniorDev(String),
    SeniorDev(String),
}

enum Action {
    WIP,
    Feature(String),        // explain feature
    BugFix(String, String), // 1: What was the bug? 2: How was fixed?
    Merge(i32),             // Branch ID
}

impl JobTitles {
    fn return_job(&self) -> String {
        match self {
            JobTitles::SummerIntern(_) => return String::from("Summer intern"),
            JobTitles::FallIntern(_) => return String::from("Fall intern"),
            JobTitles::JuniorDev(_) => return String::from("Junior developer"),
            JobTitles::SeniorDev(_) => return String::from("Senior developer"),
        }
    }
}

fn main() {
    // Enum Values
    let joe_job = JobTitles::JuniorDev("11/26".to_string());
    let chad_job = JobTitles::SummerIntern(2026);

    println!("Joe is a {}", joe_job.return_job());
    println!("Chad is a {}", chad_job.return_job());
}
