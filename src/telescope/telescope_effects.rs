use rand::distr::Distribution;
use rand_distr::{Normal, Poisson};
pub const DETECTOR_SIZE:usize = 4096;

/*
There are two types of detector effects:
1. VaryingTelescopeEffects: Application of these effects depends on which detector/pixel.
2. NonVaryingTelescopeEffects: Not dependent on which detector or where on the detectors.
The effect might be random such as readnoise,
*/

pub enum VaryingTelescopeEffects{
    VaryingDarkCurrent([[f64; DETECTOR_SIZE];DETECTOR_SIZE]),
    VaryingReadNoise([[f64; DETECTOR_SIZE];DETECTOR_SIZE]),
}

pub enum NonVaryingTelescopeEffects{
    DarkCurrent(f64),
    ExposureTime(f64),
    Poisson,
    ReadNoise(Normal<f64>),
    Gain(f64),
    Saturation(f64),
    Floor
}


pub trait VaryingTelescopeEffect{
   fn apply(&self, detector: usize, pixel: [usize;2], value:f64 ) -> f64;

}
pub trait NonVaryingTelescopeEffect{

    fn apply(&self, value:f64) ->f64;
}

impl NonVaryingTelescopeEffect for NonVaryingTelescopeEffects{
    fn apply(&self, value: f64) -> f64 {
        match self{
            NonVaryingTelescopeEffects::DarkCurrent(average) => {
                value + average
            }
            NonVaryingTelescopeEffects::ExposureTime(time_in_seconds) => {
                value*time_in_seconds
            }
            NonVaryingTelescopeEffects::Poisson => {
                let distribution = Poisson::new(value).unwrap();
                distribution.sample(&mut rand::rng())
            }
            NonVaryingTelescopeEffects::ReadNoise(normal_distribution) => {
                value + normal_distribution.sample(&mut rand::rng())
            }
            NonVaryingTelescopeEffects::Gain(gain) => {
                value/gain
            }
            NonVaryingTelescopeEffects::Floor => {
                value.floor()
            }
            NonVaryingTelescopeEffects::Saturation(saturation) => {
                if &value > saturation{
                    *saturation
                }else{
                    value
                }
            }
        }
    }
}






