use std::f32::consts::{FRAC_PI_2, PI, TAU};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Ease {
    #[default]
    Linear,
    InSine,
    OutSine,
    InOutSine,
    InQuad,
    OutQuad,
    InOutQuad,
    InCubic,
    OutCubic,
    InOutCubic,
    InQuart,
    OutQuart,
    InOutQuart,
    InQuint,
    OutQuint,
    InOutQuint,
    InExpo,
    OutExpo,
    InOutExpo,
    InCirc,
    OutCirc,
    InOutCirc,
    InBack,
    OutBack,
    InOutBack,
    InBounce,
    OutBounce,
    InOutBounce,
    InElastic,
    OutElastic,
    InOutElastic,
}

impl Ease {
    #[inline]
    pub fn sample(self, t: f32) -> f32 {
        match self {
            Self::Linear => t,

            Self::InSine => 1.0 - (t * FRAC_PI_2).cos(),
            Self::OutSine => (t * FRAC_PI_2).sin(),
            Self::InOutSine => -0.5 * ((PI * t).cos() - 1.0),

            Self::InQuad => t * t,
            Self::OutQuad => -t * (t - 2.0),
            Self::InOutQuad => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    let u = -2.0 * t + 2.0;
                    1.0 - 0.5 * u * u
                }
            }

            Self::InCubic => t * t * t,
            Self::OutCubic => {
                let u = t - 1.0;
                u * u * u + 1.0
            }
            Self::InOutCubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    let u = -2.0 * t + 2.0;
                    1.0 - 0.5 * u * u * u
                }
            }

            Self::InQuart => t * t * t * t,
            Self::OutQuart => {
                let u = t - 1.0;
                1.0 - u * u * u * u
            }
            Self::InOutQuart => {
                if t < 0.5 {
                    8.0 * t * t * t * t
                } else {
                    let u = -2.0 * t + 2.0;
                    1.0 - 0.5 * u * u * u * u
                }
            }

            Self::InQuint => t * t * t * t * t,
            Self::OutQuint => {
                let u = t - 1.0;
                u * u * u * u * u + 1.0
            }
            Self::InOutQuint => {
                if t < 0.5 {
                    16.0 * t * t * t * t * t
                } else {
                    let u = -2.0 * t + 2.0;
                    1.0 - 0.5 * u * u * u * u * u
                }
            }

            Self::InExpo => {
                if t <= 0.0 {
                    0.0
                } else {
                    (2.0_f32).powf(10.0 * (t - 1.0))
                }
            }
            Self::OutExpo => {
                if t >= 1.0 {
                    1.0
                } else {
                    1.0 - (2.0_f32).powf(-10.0 * t)
                }
            }
            Self::InOutExpo => {
                if t <= 0.0 {
                    0.0
                } else if t >= 1.0 {
                    1.0
                } else if t < 0.5 {
                    0.5 * (2.0_f32).powf(20.0 * t - 10.0)
                } else {
                    1.0 - 0.5 * (2.0_f32).powf(-20.0 * t + 10.0)
                }
            }

            Self::InCirc => 1.0 - (1.0 - t * t).max(0.0).sqrt(),
            Self::OutCirc => {
                let u = t - 1.0;
                (1.0 - u * u).max(0.0).sqrt()
            }
            Self::InOutCirc => {
                if t < 0.5 {
                    0.5 * (1.0 - (1.0 - 4.0 * t * t).max(0.0).sqrt())
                } else {
                    let u = -2.0 * t + 2.0;
                    0.5 * (1.0 - (1.0 - u * u).max(0.0).sqrt() + 1.0)
                }
            }

            Self::InBack => {
                const C1: f32 = 1.70158;
                const C3: f32 = C1 + 1.0;
                C3 * t * t * t - C1 * t * t
            }
            Self::OutBack => {
                const C1: f32 = 1.70158;
                const C3: f32 = C1 + 1.0;
                1.0 + C3 * (t - 1.0).powi(3) + C1 * (t - 1.0).powi(2)
            }
            Self::InOutBack => {
                const C1: f32 = 1.70158;
                const C2: f32 = C1 * 1.525;
                if t < 0.5 {
                    let u = 2.0 * t;
                    0.5 * (u * u * ((C2 + 1.0) * u - C2))
                } else {
                    let u = 2.0 * t - 2.0;
                    0.5 * (u * u * ((C2 + 1.0) * u + C2) + 2.0)
                }
            }

            Self::InBounce => 1.0 - Self::OutBounce.sample(1.0 - t),
            Self::OutBounce => bounce_out_unit(t),
            Self::InOutBounce => {
                if t < 0.5 {
                    0.5 * (1.0 - Self::OutBounce.sample(1.0 - 2.0 * t))
                } else {
                    0.5 * (1.0 + Self::OutBounce.sample(2.0 * t - 1.0))
                }
            }

            Self::InElastic => {
                if t <= 0.0 {
                    0.0
                } else if t >= 1.0 {
                    1.0
                } else {
                    const C4: f32 = TAU / 3.0;
                    -(2.0_f32).powf(10.0 * t - 10.0) * ((t * 10.0 - 10.75) * C4).sin()
                }
            }
            Self::OutElastic => {
                if t <= 0.0 {
                    0.0
                } else if t >= 1.0 {
                    1.0
                } else {
                    const C4: f32 = TAU / 3.0;
                    (2.0_f32).powf(-10.0 * t) * ((t * 10.0 - 0.75) * C4).sin() + 1.0
                }
            }
            Self::InOutElastic => {
                if t <= 0.0 {
                    0.0
                } else if t >= 1.0 {
                    1.0
                } else {
                    const C5: f32 = TAU / 4.5;
                    if t < 0.5 {
                        -0.5 * (2.0_f32).powf(20.0 * t - 10.0) * ((20.0 * t - 11.125) * C5).sin()
                    } else {
                        0.5 * (2.0_f32).powf(-20.0 * t + 10.0) * ((20.0 * t - 11.125) * C5).sin()
                            + 1.0
                    }
                }
            }
        }
    }

    #[inline]
    pub fn evaluate(self, time: f32, duration: f32) -> f32 {
        if duration <= 0.0 {
            return if time >= 0.0 { 1.0 } else { 0.0 };
        }
        self.sample(time / duration)
    }
}

#[inline]
fn bounce_out_unit(mut x: f32) -> f32 {
    const N1: f32 = 7.5625;
    const D1: f32 = 2.75;

    if x < 1.0 / D1 {
        N1 * x * x
    } else if x < 2.0 / D1 {
        x -= 1.5 / D1;
        N1 * x * x + 0.75
    } else if x < 2.5 / D1 {
        x -= 2.25 / D1;
        N1 * x * x + 0.9375
    } else {
        x -= 2.625 / D1;
        N1 * x * x + 0.984375
    }
}
