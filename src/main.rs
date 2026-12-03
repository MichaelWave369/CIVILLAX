use civillax::{Policy, Village, MAX_DAYS};

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 3 {
        return Err("usage: civillax SEED DAYS ration|repair|upstream".into());
    }
    let seed = args[0].parse::<u64>().map_err(|_| "invalid seed")?;
    let days = args[1].parse::<u32>().map_err(|_| "invalid days")?;
    if days > MAX_DAYS {
        return Err(format!("days must be 0..={MAX_DAYS}"));
    }
    let policy = Policy::parse(&args[2]).ok_or("invalid policy")?;
    let mut village = Village::new(seed);
    println!("seed,day,policy,inflow,stock_before,distributed,stock_after,unmet,purifier_before,purifier_after,allocations_by_id");
    for _ in 0..days {
        let r = village.step(policy)?;
        let allocations = r.allocations.iter().map(u32::to_string).collect::<Vec<_>>().join(";");
        println!("{},{},{},{},{},{},{},{},{},{},{}", seed, r.day, args[2], r.inflow,
            r.stock_before, r.distributed, r.stock_after, r.unmet, r.purifier_before,
            r.purifier_after, allocations);
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
