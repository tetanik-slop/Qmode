// The counter reports active-time performance relative to nominal, not utilization.
pub fn fastest(samples: impl Iterator<Item = (u32, f64)>) -> Option<u32> {
    samples
        .filter_map(|(base, percent)| {
            let mhz = base as f64 * percent / 100.;
            if base > 0 && (1.0..=9999.).contains(&mhz) {
                Some(mhz.round() as u32)
            } else {
                None
            }
        })
        .max()
}
#[test]
fn boost_above_nominal() {
    for (percent, mhz) in [(95., 1900), (150., 3000), (220., 4400)] {
        assert_eq!(
            fastest([(2000, percent), (1500, 100.)].into_iter()),
            Some(mhz)
        )
    }
}
#[test]
fn reject_invalid() {
    assert_eq!(
        fastest([(2000, f64::NAN), (0, 100.), (2000, 0.), (2000, 900.)].into_iter()),
        None
    );
    assert_eq!(fastest([(2000, -1.), (1500, 180.)].into_iter()), Some(2700));
}
