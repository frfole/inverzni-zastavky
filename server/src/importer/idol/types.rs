use serde::Deserialize;

/// Represents the structure of relevant data from GML obtained from https://dopravnimapy.kraj-lbc.cz/opendata/zastavky_gml_wgs84.zip
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FeatureCollection {
    #[serde(rename = "featureMember")]
    pub feature_member: Vec<FeatureMember>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FeatureMember {
    #[serde(rename = "zastavky_idol")]
    pub stop: IdolStop,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IdolStop {
    /// Name of the stop
    #[serde(rename = "NAZEV")]
    pub name: String,
    /// First coordinate (latitude) of the stop in EPSG:4326
    #[serde(rename = "WGS_LAT")]
    pub lat: f64,
    /// Second coordinate (longitude) of the stop in EPSG:4326
    #[serde(rename = "WGS_LON")]
    pub lon: f64,
}
