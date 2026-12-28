//! One repeatable way to turn a number into an unrelated one, for grain,
//! rain and anything else that should look irregular but never flicker.
//!
//! Two rounds of shift and multiply. The multipliers and shifts come from a
//! random search of our own, scored by how evenly one changed input bit
//! spreads over the output.

const FACTORS: [u32; 2] = [0x9915_9863, 0xc2a2_44bd];
const SHIFTS: [u32; 3] = [14, 14, 17];

/// The same functions for shaders. Put this text in front of the shader's own.
pub const WGSL: &str = include_str!("scatter.wgsl");

pub fn scatter(seed: u32) -> u32 {
    let n = (seed ^ (seed >> SHIFTS[0])).wrapping_mul(FACTORS[0]);
    let n = (n ^ (n >> SHIFTS[1])).wrapping_mul(FACTORS[1]);
    n ^ (n >> SHIFTS[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_uses_the_same_numbers() {
        let [a, b, c] = SHIFTS;
        let [f, g] = FACTORS;
        for line in [
            format!("var n=(seed^(seed>>{a}u))*{f:#010x}u;"),
            format!("n=(n^(n>>{b}u))*{g:#010x}u;"),
            format!("return n^(n>>{c}u);"),
        ] {
            assert!(WGSL.contains(&line), "{line}");
        }
    }

    #[test]
    fn one_changed_bit_changes_about_half_of_the_result() {
        const SEEDS: u32 = 4096;
        for bit in 0..32 {
            let mut flips = [0u32; 32];
            for seed in 0..SEEDS {
                let change = scatter(seed) ^ scatter(seed ^ (1 << bit));
                for (i, count) in flips.iter_mut().enumerate() {
                    *count += (change >> i) & 1;
                }
            }
            // The callers read the upper 24 bits.
            for (i, count) in flips.iter().enumerate().skip(8) {
                let share = f64::from(*count) / f64::from(SEEDS);
                assert!((0.4..0.6).contains(&share), "{bit} to {i}: {share}");
            }
        }
    }
}
