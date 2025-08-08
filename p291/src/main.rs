use primal::is_prime;

fn main() {
    let limit: u64 = 5 * 1_000_000_000_000_000;
    let step = 5 * 100_000;

    let mut cnt = 1;
    let mut n: u64 = 1;
    let mut p: u64 = 1;
    let mut last_pcn = 0;

    while p < limit {
        if is_prime(p) {
            cnt += 1;
        }
        n += 1;
        p = 2 * n * n + 2 * n + 1;
        let t = n / step;
        if t > last_pcn {
            last_pcn = t;
            println!("{}%", last_pcn);
        }
    }
    println!("Result:");
    println!("cnt = {}", cnt);
}
