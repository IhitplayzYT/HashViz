use crate::{helper::Helper::CLI, random::Random::Rng};

mod helper;
mod random;

fn main() {
    let mut clargs = CLI::new();
    clargs.Parse_Args();
    let mut rng = Rng::seed_str(&clargs.hash);
    let mut fmax = clargs.chr_hist[0].1; // MOst freq char
    for &(_, count) in &clargs.chr_hist { fmax = fmax.max(count); }
    let chars: Vec<(u8, usize)> = clargs.chr_hist.iter().copied().filter(|(ch, _)| *ch != b' ').collect();
    let n: usize = chars.iter().map(|(_, count)| count).sum();
    let mut char_cdf = chars.clone();
    for i in 1..char_cdf.len() { char_cdf[i].1 += char_cdf[i - 1].1; } 
    // Place according to a seeded spatial density field
    // Space weigth = fmax (2 + (fmax/max(1,n)))
    let space_weight = (fmax as f64 * (2.0 + fmax as f64 / n.max(1) as f64)) as usize;
    let density = n as f64 / (n + space_weight) as f64;
    let area = clargs.dimx * clargs.dimy;
    let n_clusters = (area / 100).clamp(2, 7);
    // Each cluster have (x,y,skew_x,skew_y)
    let clusters: Vec<(f64, f64, f64, f64)> = (0..n_clusters).map(|_| {(rng.uniform(),rng.uniform(),0.12 + rng.uniform() * 0.13,0.18 + rng.uniform() * 0.18)}).collect();
    let mut density_field = Vec::with_capacity(area);
    for y in 0..clargs.dimy {
        for x in 0..clargs.dimx {
            // +0.5 since center at 0,0 or edge would generate weird cluster shapes
            let (nx,ny) = ((x as f64 + 0.5) / clargs.dimx.max(1) as f64,(y as f64 + 0.5) / clargs.dimy.max(1) as f64);

            // 2D Gaussian rbf 
            let peak = clusters.iter().map(|&(x, y, rx, ry)| {
                let (dx,dy) = ((nx - x) / rx,(ny - y) / ry);
                (-0.5 * (dx * dx + dy * dy)).exp()
            }).fold(0.0_f64, f64::max);
            density_field.push(0.015 + peak);
        }
    }

    let mean_density = if density_field.is_empty() { 1.0 } else { density_field.iter().sum::<f64>() / density_field.len() as f64 };
    let weights: Vec<f64> = density_field.iter().map(|d| d / mean_density).collect(); // Normalised weights
    let odds = density / (1.0 - density);
    let (mut l,mut r) = (0.0,1.0);
    for _ in 0..48 {
        let mid = (l + r) / 2.0;
        let avg = if weights.is_empty() { 0.0 } else { weights.iter().map(|w| (mid * odds * w) / (1.0 + mid * odds * w)).sum::<f64>() / weights.len() as f64 };
        if avg < density { l = mid; } else { r = mid; }
    }
    let scale = (l + r) / 2.0;
    if clargs.dbg{ println!("{clargs:?}"); }

    // Print the grid
    println!("+{}+","-".repeat(clargs.dimx+2));
    for y in 0..clargs.dimy{
        let mut buff = String::new();
        buff += "| ";
        for x in 0..clargs.dimx{
            let idx = y * clargs.dimx + x;
            let local_odds = scale * odds *  weights.get(idx).copied().unwrap_or(1.0);
            let local_density = local_odds / (1.0 + local_odds);
            if rng.uniform() < local_density {
                let char_idx = ((rng.uniform() * n as f64) as usize).clamp(0, n.saturating_sub(1));
                let idx = char_cdf.partition_point(|&(_, acc)| acc <= char_idx);
                buff.push(chars[idx].0 as char);
            } else { buff.push(' '); }
        }
        buff += " |";
        println!("{buff}");
    }
    println!("+{}+","-".repeat(clargs.dimx+2));
}
