
use std::os::raw::c_uint;
use num_derive::FromPrimitive;
use raylib::ffi::__va_start;
use raylib::prelude::*;



#[derive(Default, PartialEq, Copy, Clone)]
pub enum Movement{
    #[default]
    None,
    Powder,
    Liquid,
    Gas
}


// Materials in the sandbox. To add one: add id here before count, add matching row to elements table
#[derive(Clone, Copy, Default, FromPrimitive, PartialEq)]
pub enum ElementId {
    #[default]
    Empty = 0,
    Sand = 1,
    Water = 2,
    Stone = 3,
    Wood = 4,
    Fire = 5,
    Smoke = 6,
    Ember = 7,
    Count = 8
}

#[derive(Default, PartialEq, Copy, Clone)]
pub struct  Element{
    pub id: &'static str,
    pub color: Color,
    pub color_jitter: u8, //brightness variation
    pub flickers: bool, //re-roll brightness every frame
    pub movement: Movement,
    pub density : u8, //can push aside liquids/ gases lighter than self
    pub dispersion : u8, //liquids/gases: max cells sideways per frame


    //if lifetime max > 0, lifetime = random number between min and max then becomes decays_into
    pub lifetime_min : u8,
    pub lifetime_max: u8,
    pub decays_into : ElementId

    //Burning

    //Emission

}

impl Element{
    fn new(id: &'static str, color: Color, color_jitter: u8, flickers: bool,
           movement: Movement, density: u8, dispersion: u8, lifetime_min: u8,
    lifetime_max: u8, decays_into: ElementId) -> Self{
        Self{
            id, color, color_jitter, flickers,
            movement, density, dispersion, lifetime_min,
            lifetime_max, decays_into
        }
    }
    //Default setter function meant to save time currently doesn't work with static declaration
     //fn default()->Self{
       // Self{
          //  id: " ", color: Color::new(0,0,0,0), color_jitter: 0, flickers: false, movement: Movement::None,
          //  density:0, dispersion:0, lifetime_min:0,
          //  lifetime_max:0, decays_into:ElementId::Empty
       // }
   // }
}


pub static  ELEMENTS: [Element; 8] =
    [
    Element{
        id:"Empty",
        color: Color::new(20, 20, 26, 255),
        color_jitter: 0, //brightness variation
        flickers: false, //re-roll brightness every frame
        movement: Movement::None,
        density : 0, //can push aside liquids/ gases lighter than self
        dispersion : 0, //liquids/gases: max cells sideways per frame


        //if lifetime max > 0, lifetime = random number between min and max then becomes decays_into
        lifetime_min : 0,
        lifetime_max: 0,
        decays_into: ElementId::Empty,
    }, // empty

    Element{
        id:"Sand",
        color: Color::new(219, 187, 110, 255),
        color_jitter: 24,
        movement: Movement::Powder,
        density: 150,
        flickers: false,
        dispersion: 0,
        lifetime_min:0,
        lifetime_max:0,
        decays_into: ElementId::Empty
    }, // sand

    Element{
        id:"Water",
        color: Color::new(48, 110, 220, 255),
        color_jitter: 10,
        flickers: false,
        movement: Movement::Liquid,
        density : 100,
        dispersion : 5,

        lifetime_min :0,
        lifetime_max: 0,
        decays_into : ElementId::Water,
    }, // water

    Element{
        id:"Stone",
        color: Color::new(120, 120, 128, 255),
        color_jitter: 18,
        flickers: false,
        movement: Movement::None,
        density : 255,
        dispersion :0 ,
        lifetime_min :0,
        lifetime_max: 0,
        decays_into : ElementId::Stone,
    } , //stone

    Element{
        id:"Wood",
        color: Color::new(115, 74, 42, 255),
        color_jitter: 16,
        flickers: false,
        movement: Movement::None,
        density : 255,
        dispersion : 0,
        lifetime_min :0,
        lifetime_max: 0,
        decays_into : ElementId::Wood,
        //burns_into : ElementId::Ember
    } , // wood

    Element{
        id:"Fire",
        color: Color::new(255, 120, 30, 255),
        color_jitter: 50,
        flickers: true,
        movement: Movement::Gas,
        density : 1,
        dispersion : 1,
        lifetime_min :15,
        lifetime_max: 45,
        decays_into : ElementId::Stone
        //ignites: true

    } , // fire

    Element{
        id:"Smoke",
        color: Color::new(70, 70, 74, 255),
        color_jitter: 12,
        flickers: false,
        movement: Movement::Gas,
        density : 2,
        dispersion : 2,
        lifetime_min :40,
        lifetime_max: 120,
        decays_into : ElementId::Empty,

    } , // smoke

    Element{
        id:"Ember",
        color: Color::new(230, 70, 20, 255),
        color_jitter: 40,
        flickers: true,
        movement: Movement::None,
        density : 255,
        dispersion : 0,
        lifetime_min :60,
        lifetime_max: 160,
        decays_into : ElementId::Smoke
        //ignites: true
        //emits: ElementId::Fire
        //emitChance: 40

    } // ember
 ];

pub fn element_def(id: ElementId ) -> &'static Element{
    &ELEMENTS[id as usize]

}

fn main(){
   /* let elements:[Element; 8] =
        [
        Element{
        id:"Empty",
        color: Color::new(20, 20, 26, 255),
        color_jitter: 0, //brightness variation
        flickers: false, //re-roll brightness every frame
        movement: Movement::None,
        density : 0, //can push aside liquids/ gases lighter than self
        dispersion : 0, //liquids/gases: max cells sideways per frame


        //if lifetime max > 0, lifetime = random number between min and max then becomes decays_into
        lifetime_min : 0,
        lifetime_max: 0,
        decays_into: ElementId::Empty,
    }, // empty

    Element{
        id:"Sand",
        color: Color::new(219, 187, 110, 255),
        color_jitter: 24,
        movement: Movement::Powder,
        density: 150,
        flickers: false,
        dispersion: 0,
        lifetime_min:0,
        lifetime_max:0,
        decays_into: ElementId::Empty
    }, // sand

    Element{
        id:"Water",
        color: Color::new(48, 110, 220, 255),
        color_jitter: 10,
        flickers: false,
        movement: Movement::Liquid,
        density : 100,
        dispersion : 5,

        lifetime_min :0,
        lifetime_max: 0,
        decays_into : ElementId::Water,
    }, // water

    Element{
        id:"Stone",
        color: Color::new(120, 120, 128, 255),
        color_jitter: 18,
        flickers: false,
        movement: Movement::None,
        density : 255,
        dispersion :0 ,
        lifetime_min :0,
        lifetime_max: 0,
        decays_into : ElementId::Stone,
    } , //stone

    Element{
        id:"Wood",
        color: Color::new(115, 74, 42, 255),
        color_jitter: 16,
        flickers: false,
        movement: Movement::None,
        density : 255,
        dispersion : 0,
        lifetime_min :0,
        lifetime_max: 0,
        decays_into : ElementId::Wood,
        //burns_into : ElementId::Ember
    } , // wood

    Element{
        id:"Fire",
        color: Color::new(255, 120, 30, 255),
        color_jitter: 50,
        flickers: true,
        movement: Movement::Gas,
        density : 1,
        dispersion : 1,
        lifetime_min :15,
        lifetime_max: 45,
        decays_into : ElementId::Stone
        //ignites: true

    } , // fire

    Element{
        id:"Smoke",
        color: Color::new(70, 70, 74, 255),
        color_jitter: 12,
        flickers: false,
        movement: Movement::Gas,
        density : 2,
        dispersion : 2,
        lifetime_min :40,
        lifetime_max: 120,
        decays_into : ElementId::Empty,

    } , // smoke

    Element{
        id:"Ember",
        color: Color::new(230, 70, 20, 255),
        color_jitter: 40,
        flickers: true,
        movement: Movement::None,
        density : 255,
        dispersion : 0,
        lifetime_min :60,
        lifetime_max: 160,
        decays_into : ElementId::Smoke
        //ignites: true
        //emits: ElementId::Fire
        //emitChance: 40

    } // ember
    ];
    */
}
