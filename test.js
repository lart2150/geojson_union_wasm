import {geojson_union} from "./pkg/geojson_union_wasm.js";
import { union } from "@turf/union";
import fs from "node:fs";
import { performance } from 'node:perf_hooks';

const unionString = geojson_union([
    `{"features":[
    {"geometry":{"coordinates":[[[4,0],[4,4],[8,4],[8,0],[4,0]]],"type":"Polygon"},"properties":{},"type":"Feature"},
    {"geometry":{"coordinates":[[[0,0],[0,4],[4,4],[4,0],[0,0]]],"type":"Polygon"},"properties":{},"type":"Feature"}],
    "type":"FeatureCollection"}`
]);
console.log('Union result:', JSON.parse(unionString));


const json = fs.readFileSync("cb_2018_us_county_500k.json", "utf8");
let startTime = performance.now();
const rustUnion = geojson_union([json]);
const rustDuration = performance.now() - startTime
fs.writeFileSync("cb_2018_us_county_500k_union_rust.json", rustUnion);

const parsedJson = JSON.parse(json);
startTime = performance.now();
const turfUnion = union(parsedJson);
const turfDuration = performance.now() - startTime
fs.writeFileSync("cb_2018_us_county_500k_union_turf.json", JSON.stringify(turfUnion));

console.log(`Rust GeoJSON union took ${rustDuration} ms`);
console.log(`Turf.js GeoJSON union took ${turfDuration} ms`);