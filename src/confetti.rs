use macroquad::prelude::*;
use macroquad::rand::gen_range;

const COLORS: [Color; 7] = [
    Color::new(1.00, 0.32, 0.45, 1.0),
    Color::new(1.00, 0.78, 0.25, 1.0),
    Color::new(0.30, 0.90, 0.65, 1.0),
    Color::new(0.30, 0.65, 1.00, 1.0),
    Color::new(0.68, 0.45, 1.00, 1.0),
    Color::new(1.00, 0.55, 0.25, 1.0),
    Color::new(1.00, 0.45, 0.80, 1.0),
];

struct Particle {
    position: Vec2,
    velocity: Vec2,

    size: Vec2,
    color: Color,

    rotation: f32,
    rotation_speed: f32,

    flip: f32,
    flip_speed: f32,

    age: f32,
    lifetime: f32,
}

pub struct Confetti {
    particles: Vec<Particle>,
}

// 参数	当前值	调大后的效果
// count	100	彩片更加密集
// speed	200～600	喷射得更远、更高
// gravity	350	下落速度更快
// drag	0.65	空气阻力更强，飞行距离缩短
// wind	25	左右飘动更加明显
// rotation_speed	-8～8	平面旋转更快
// flip_speed	4～12	纸片翻滚更快
// lifetime	2～4	特效持续时间更长
// spread	70°	喷射范围更广

impl Confetti {
    pub fn new() -> Self {
        Self {
            particles: Vec::with_capacity(512),
        }
    }

    /// direction: 喷射方向（弧度）
    /// spread: 喷射角度范围（弧度）
    /// count: 粒子数量
    pub fn burst(&mut self, position: Vec2, direction: f32, spread: f32, count: usize) {
        for _ in 0..count {
            let angle = direction + gen_range(-spread * 0.5, spread * 0.5);

            let speed = gen_range(200.0, 600.0);

            let velocity = vec2(angle.cos() * speed, angle.sin() * speed);

            let color = COLORS[gen_range(0, COLORS.len())];

            self.particles.push(Particle {
                position,
                velocity,

                size: vec2(gen_range(4.0, 10.0), gen_range(6.0, 14.0)),
                color,

                rotation: gen_range(0.0, std::f32::consts::TAU),
                rotation_speed: gen_range(-8.0, 8.0),

                flip: gen_range(0.0, std::f32::consts::TAU),
                flip_speed: gen_range(4.0, 12.0),

                age: 0.0,
                lifetime: gen_range(2.0, 4.0),
            });
        }
    }

    pub fn update(&mut self, dt: f32) {
        let gravity = 350.0;
        let drag = 0.65;
        let wind = 25.0;

        for p in &mut self.particles {
            p.age += dt;

            // 重力
            p.velocity.y += gravity * dt;

            // 空气阻力
            p.velocity *= (-drag * dt).exp();

            // 模拟纸片在空气中的左右飘动
            let flutter = p.flip.sin() * wind;

            p.position += (p.velocity + vec2(flutter, 0.0)) * dt;

            // 平面旋转
            p.rotation += p.rotation_speed * dt;

            // 模拟立体翻转
            p.flip += p.flip_speed * dt;
        }

        self.particles.retain(|p| p.age < p.lifetime);
    }

    pub fn draw(&self) {
        for p in &self.particles {
            let remaining = p.lifetime - p.age;

            // 最后 0.6 秒逐渐淡出
            let alpha = (remaining / 0.6).clamp(0.0, 1.0);

            // 使用宽度变化模拟纸片的三维翻转
            let flip = p.flip.cos().abs();
            let width = p.size.x * flip.max(0.08);
            let height = p.size.y;

            let mut color = p.color;
            color.a *= alpha;

            // 模拟翻转过程中受光面的变化
            let brightness = 0.6 + flip * 0.4;

            color.r *= brightness;
            color.g *= brightness;
            color.b *= brightness;

            draw_rectangle_ex(
                p.position.x,
                p.position.y,
                width,
                height,
                DrawRectangleParams {
                    offset: vec2(0.5, 0.5),
                    rotation: p.rotation,
                    color,
                },
            );
        }
    }

    pub fn is_active(&self) -> bool {
        !self.particles.is_empty()
    }

    pub fn clear(&mut self) {
        self.particles.clear();
    }
}

impl Default for Confetti {
    fn default() -> Self {
        Self::new()
    }
}
