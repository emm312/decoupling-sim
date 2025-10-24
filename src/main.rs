use core::f64;
use std::ops::Range;

use clap::Parser;
use plotly::{Layout, Plot, Scatter, layout::{Axis, AxisType}};

#[derive(Parser)]
struct Args {
    #[arg(short, long)]
    capacitance: f64,

    #[arg(long, default_value_t=0.017)]
    esr: f64,

    #[arg(long)]
    min_freq: f64,

    #[arg(long)]
    max_freq: f64,

    #[arg(long, default_value_t=10000)]
    step: usize
}

fn main() {
    let args = Args::parse();

    let data = find_bw_over_esl_range(args.capacitance, args.esr, 0.1e-9..2e-9, 100.);

    let mut plot = Plot::new();
    let trace = Scatter::new(data.iter().map(|a| a.0).collect(), data.iter().map(|a| a.1).collect());
    plot.add_trace(trace);

    plot.set_layout(Layout::new()
        .x_axis(Axis::new().type_(AxisType::Log))
        .y_axis(Axis::new().type_(AxisType::Log))
    );

    plot.write_html("out.html");
}

fn find_bw_over_esl_range(capacitance: f64, esr: f64, esl_range: Range<f64>, min_impedance: f64) -> Vec<(f64, usize)> {

    let mut ret = Vec::new();


    let mut esl = esl_range.start;
    let mut bw = 0;
    loop {
        let mut f_l = 0;

        let mut freq = 1;
        let mut found_low = false;
        loop {
            let x_c = 1./(2. * f64::consts::PI * freq as f64 * capacitance);
            let x_l = 2. * f64::consts::PI * freq as f64 * esl;
            let impedance = (esr.powi(2) + (x_l - x_c).powi(2)).sqrt();
            if impedance < min_impedance && !found_low {
                f_l = freq;
                found_low = true
            } else if impedance > min_impedance && found_low {
                bw = freq - f_l;
                break;
            }

            freq += 1000;
        }

        ret.push((esl, bw));

        if esl > esl_range.end {
            break;
        } else {
            esl += 0.01e-9;
        }
    }

    ret
}