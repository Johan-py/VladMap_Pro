use geo::EuclideanDistance;
use geo::Point;

pub fn calculate_distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let p1 = Point::new(lon1, lat1);
    let p2 = Point::new(lon2, lat2);
    p1.euclidean_distance(&p2)
}

pub fn haversine_distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let p1 = geo::Point::new(lon1, lat1).to_radians();
    let p2 = geo::Point::new(lon2, lat2).to_radians();
    let diff = p1 - p2;
    let dlat = diff.y();
    let dlon = diff.x();
    let a = (dlat / 2.0).sin().powi(2)
        + p1.y().cos() * p2.y().cos() * (dlon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().asin();
    6371.0 * c
}
