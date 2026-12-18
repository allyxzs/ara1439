//! Stellar evolution core: mass -> luminosity, radius, temperature,
//! main-sequence lifetime, spectral class and final fate (textbook scalings).

#[derive(Debug, Clone, PartialEq)]
pub struct Star {
    pub mass: f64,          // solar masses
    pub luminosity: f64,    // solar luminosities
    pub radius: f64,        // solar radii
    pub temperature: f64,   // kelvin
    pub lifetime_gyr: f64,  // main-sequence lifetime, billions of years
    pub spectral: &'static str,
    pub fate: &'static str,
}

pub fn spectral_class(temp_k: f64) -> &'static str {
    match temp_k {
        t if t >= 30000.0 => "O",
        t if t >= 10000.0 => "B",
        t if t >= 7500.0 => "A",
        t if t >= 6000.0 => "F",
        t if t >= 5200.0 => "G",
        t if t >= 3700.0 => "K",
        _ => "M",
    }
}

pub fn fate(mass: f64) -> &'static str {
    if mass < 0.08 {
        "brown-dwarf"
    } else if mass < 0.5 {
        "helium-white-dwarf"
    } else if mass < 8.0 {
        "carbon-oxygen-white-dwarf"
    } else if mass < 25.0 {
        "neutron-star"
    } else {
        "black-hole"
    }
}

pub fn from_mass(mass: f64) -> Result<Star, String> {
    if !(0.01..=150.0).contains(&mass) {
        return Err(format!("mass must be between 0.01 and 150 solar masses, got {mass}"));
    }
    let luminosity = mass.powf(3.5);
    let radius = mass.powf(0.8);
    // Stefan-Boltzmann relative to the Sun (5778 K).
    let temperature = 5778.0 * (luminosity / (radius * radius)).powf(0.25);
    // Fuel ~ mass, burn rate ~ luminosity: t ~ 10 Gyr * M^-2.5.
    let lifetime_gyr = 10.0 * mass.powf(-2.5);
    Ok(Star {
        mass,
        luminosity,
        radius,
        temperature,
        lifetime_gyr,
        spectral: spectral_class(temperature),
        fate: fate(mass),
    })
}

/// Life stages with the fraction of the main-sequence lifetime at which
/// each begins (teaching approximation).
pub fn stages(mass: f64) -> Vec<(&'static str, f64)> {
    if mass < 0.08 {
        return vec![("protostar", 0.0), ("brown-dwarf-cooling", 0.01)];
    }
    let mut v = vec![
        ("protostar", 0.0),
        ("main-sequence", 0.001),
        ("subgiant", 1.0),
        ("red-giant", 1.08),
    ];
    if mass >= 8.0 {
        v.push(("supergiant", 1.12));
        v.push(("supernova", 1.15));
    } else {
        v.push(("planetary-nebula", 1.12));
    }
    v.push((fate(mass), 1.16));
    v
}

/// Sample points along the main sequence for the HR diagram.
pub fn hr_points() -> Vec<Star> {
    [0.1, 0.3, 0.5, 0.8, 1.0, 1.5, 2.0, 3.0, 5.0, 8.0, 15.0, 30.0, 60.0]
        .iter()
        .filter_map(|m| from_mass(*m).ok())
        .collect()
}

pub fn star_json(s: &Star) -> String {
    let stages: Vec<String> = stages(s.mass)
        .iter()
        .map(|(name, frac)| format!("{{\"stage\":\"{name}\",\"at_fraction\":{frac}}}"))
        .collect();
    format!(
        "{{\"mass\":{},\"luminosity\":{:.6},\"radius\":{:.4},\"temperature\":{:.0},\"lifetime_gyr\":{:.6},\"spectral\":\"{}\",\"fate\":\"{}\",\"stages\":[{}]}}",
        s.mass, s.luminosity, s.radius, s.temperature, s.lifetime_gyr, s.spectral, s.fate,
        stages.join(",")
    )
}

pub fn demo_json() -> String {
    let pts: Vec<String> = hr_points().iter().map(star_json).collect();
    format!(
        "{{\"reference_date\":\"2026-12-18\",\"sun\":{},\"hr_points\":[{}]}}",
        star_json(&from_mass(1.0).unwrap()),
        pts.join(",")
    )
}
