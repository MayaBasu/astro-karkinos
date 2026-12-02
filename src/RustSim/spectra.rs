use crate::RustSim::deep_config::*;

pub struct SpectralResponse<T>{
    //Units of SpectraResponse data is "fractional"
    data: [T;WAVE_STEPS]
}
pub struct Spectrum<T>{
    //Units of Spectrum data is "phot-lamb"
    data: [T;WAVE_STEPS]
}

impl Spectrum<Data>{
    pub fn integrate(&self) -> f64{
        if USE_SIMD{
            self.simd_sum()
        }else{
            self.naive_sum()
        }
    }
    pub fn to_band(self, band:&SpectralResponse<Data>)->f64{
        (self*band).integrate()
    }
    fn simd_sum(&self) -> f64 {
        let chunks = self.data.chunks_exact(LANES);
        let remainder = chunks.remainder();

        let sum = chunks.fold([0.0f64; LANES], |mut acc, chunk| {
            let chunk: [f64; LANES] = chunk.try_into().unwrap();
            for i in 0..LANES {
                acc[i] += chunk[i];
            }
            acc
        });

        let remainder: f64 = remainder.iter().copied().sum();

        let mut reduced = 0.0f64;
        for i in 0..LANES {
            reduced += sum[i];
        }
        reduced + remainder
    }
    fn naive_sum(&self) -> f64 {
        self.data.iter().sum()
    }

}


/*
The following impl statements allow:
 1. SpectralResponse*SpectralResponse = SpectralResponse
 2. &SpectralResponse*&SpectralResponse = SpectralResponse
 3. Spectrum*SpectralResponse = Spectrum
 4. Spectrum*&SpectralResponse = Spectrum
 */

impl std::ops::Mul for SpectralResponse<Data>{
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        let multiplied = std::array::from_fn(|i|{
            self.data[i]*rhs.data[i]
        });
        SpectralResponse {
            data: multiplied
        }
    }
}
impl std::ops::Mul for &SpectralResponse<Data>{
    type Output = SpectralResponse<Data>;
    fn mul(self, rhs: Self) -> SpectralResponse<Data> {
        let multiplied = std::array::from_fn(|i|{
            self.data[i]*rhs.data[i]
        });
        SpectralResponse {
            data: multiplied
        }
    }
}
impl std::ops::Mul<SpectralResponse<Data>> for Spectrum<Data> {
    type Output = Spectrum<Data>;

    fn mul(mut self, spectral_response: SpectralResponse<Data>) -> Spectrum<Data> {

        for i in 0..WAVE_STEPS{
            self.data[i] = self.data[i]*spectral_response.data[i]
        }
        self
    }
}
impl std::ops::Mul<&SpectralResponse<Data>> for Spectrum<Data> {
    type Output = Spectrum<Data>;

    fn mul(mut self, spectral_response: &SpectralResponse<Data>) -> Spectrum<Data> {

        for i in 0..WAVE_STEPS{
            self.data[i] = self.data[i]*spectral_response.data[i]
        }
        self
    }
}



/*
Tests:
1. native and simd sums agree
2. Integration works function/riemann sum 
3. Spectral response * spectrum test
4. Spectral response * spectral response
 */
