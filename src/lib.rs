
use anyhow::{Context, Result};
use geo::algorithm::unary_union;
use geo::orient::{Direction, Orient};
use geo::{Geometry, MultiPolygon, Polygon};
use geojson::{Feature, FeatureCollection, GeoJson, Geometry as GjGeometry, Value};
use wasm_bindgen::prelude::*;
use js_sys::Array;

/// Convert a Rust error to a `JsValue` suitable for `wasm_bindgen` exports.
fn to_js_err<E: core::fmt::Display>(e: E) -> JsValue {
    JsValue::from_str(&e.to_string())
}

/// Takes an array of GeoJSON strings, dissolves (unions) all Polygon and MultiPolygon returning a GeoJSON string.
/// const unionString = geojson_union([
///     `{"features":[
///     {"geometry":{"coordinates":[[[4,0],[4,4],[8,4],[8,0],[4,0]]],"type":"Polygon"},"properties":{},"type":"Feature"},
///     {"geometry":{"coordinates":[[[0,0],[0,4],[4,4],[4,0],[0,0]]],"type":"Polygon"},"properties":{},"type":"Feature"}],
///     "type":"FeatureCollection"}`
/// ]);
#[wasm_bindgen]
pub fn geojson_union(input: Array) -> Result<String, JsValue> {
    let mut all_polys: Vec<Polygon<f64>> = Vec::new();

    for val in input.iter() {
        // Turn each array element into a String (or empty if not a string)
        let s = val.as_string().unwrap_or_default();

        // Parse GeoJSON (fallible) and convert errors to JsValue
        let gj: GeoJson = s
            .parse()
            .with_context(|| "Failed to parse input as GeoJSON")
            .map_err(to_js_err)?;

        // Collect polygons from the parsed GeoJSON (fallible)
        let mut polys = collect_polygons(&gj).map_err(to_js_err)?;
        all_polys.append(&mut polys);
    }

    if all_polys.is_empty() {
        // Convert anyhow error to JsValue and return it
        return Err(to_js_err(anyhow::anyhow!(
            "No Polygon/MultiPolygon geometries found in any input element."
        )));
    }

    // Ensure consistent orientation
    all_polys = all_polys
        .into_iter()
        .map(|p| p.orient(Direction::Default))
        .collect();

    // Dissolve (union) polygons
    let dissolved: MultiPolygon<f64> = unary_union(&all_polys);

    // Build GeoJSON output
    // Note: requires geojson's `geo-types` feature for `Value::from(&dissolved)`
    let dissolved_value = Value::from(&dissolved);
    let dissolved_geom = GjGeometry::new(dissolved_value);
    let out_feature = Feature {
        bbox: None,
        geometry: Some(dissolved_geom),
        id: None,
        properties: None,
        foreign_members: None,
    };
    let out_fc = FeatureCollection {
        bbox: None,
        features: vec![out_feature],
        foreign_members: None,
    };

    let serialized = GeoJson::FeatureCollection(out_fc).to_string();
    Ok(serialized)
}

/// Convert a GeoJSON geometry to `geo::Geometry<f64>` and push polygons into the vector.
fn push_geometry(polys: &mut Vec<Polygon<f64>>, geom: &GjGeometry) -> Result<()> {
    let g: Geometry<f64> = Geometry::try_from(geom.clone())
        .context("Failed converting GeoJSON geometry to geo::Geometry")?;

    match g {
        Geometry::Polygon(p) => polys.push(p),
        Geometry::MultiPolygon(mp) => polys.extend(mp.0),
        _ => {
            // ignore non-polygonal geometries
        }
    }

    Ok(())
}

/// Traverse any kind of GeoJSON and collect Polygon parts as `geo::Polygon<f64>`.
fn collect_polygons(gj: &GeoJson) -> Result<Vec<Polygon<f64>>> {
    let mut polys = Vec::new();

    match gj {
        GeoJson::Geometry(geom) => push_geometry(&mut polys, geom)?,
        GeoJson::Feature(feat) => {
            if let Some(ref geom) = feat.geometry {
                push_geometry(&mut polys, geom)?;
            }
        }
        GeoJson::FeatureCollection(fc) => {
            for feat in &fc.features {
                if let Some(ref geom) = feat.geometry {
                    push_geometry(&mut polys, geom)?;
                }
            }
        }
    }

    Ok(polys)
}
