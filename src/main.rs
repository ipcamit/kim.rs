use kim::constants::{lammps_style_units, Numbering, UnitStylePreset};
use kim::model::Model;

fn main() {
    println!("Attempting to create a basic KIM model…");

    let units = lammps_style_units(UnitStylePreset::Metal);

    match Model::create(
        Numbering::ZeroBased,
        &units,
        "SW_StillingerWeber_1985_Si__MO_405512056662_006",
    ) {
        Ok((model, accepted_units)) => {
            println!("Model created. Units accepted: {accepted_units}");

            match model.influence_distance() {
                Ok(distance) => println!("Model influence distance: {distance}"),
                Err(err) => println!("Could not query influence distance: {err}"),
            }
        }
        Err(err) => {
            println!("Failed to create model: {err}");
            println!("Check kim.log");
            println!("Make sure `libkim-api` is reachable (e.g. set `KIM_API_LIB` or `LD_LIBRARY_PATH`).");
        }
    }
}
