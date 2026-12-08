use super::types::{
    DayType, Direction, Frame, Line, Operator, PassengerStopAssignment, PublicationDelivery,
    ScheduledStopPoint, ServiceJourneyPattern, ServiceLink, StopPlace, StopPointInJourneyPattern,
    TariffZone, TypedList, TypedRef, UicOperatingPeriod,
};
use std::collections::HashMap;
use std::slice;

pub trait ReferenceResolver<T> {
    fn resolve(&self, reference: &TypedRef<T>) -> Option<&T>;
}

impl<'a, T> IntoIterator for &'a TypedList<T> {
    type Item = &'a T;
    type IntoIter = slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl PublicationDelivery {
    pub fn get_operators(&self) -> HashMap<String, &Operator> {
        let mut operators = HashMap::new();
        for composite_frame in &self.data_objects.items {
            for frame in &composite_frame.frames.items {
                if let Frame::ResourceFrame { organisations, .. } = frame {
                    for operator in &organisations.items {
                        operators.insert(operator.id.clone(), operator);
                    }
                }
            }
        }
        operators
    }

    pub fn get_stop_places(&self) -> HashMap<String, &StopPlace> {
        let mut res = HashMap::new();
        for composite_frame in &self.data_objects.items {
            for frame in &composite_frame.frames.items {
                if let Frame::SiteFrame { stop_places, .. } = frame {
                    for stop_place in &stop_places.items {
                        res.insert(stop_place.id.clone(), stop_place);
                    }
                }
            }
        }
        res
    }

    pub fn get_lines(&self) -> HashMap<String, &Line> {
        let mut res = HashMap::new();
        for composite_frame in &self.data_objects.items {
            for frame in &composite_frame.frames.items {
                if let Frame::ServiceFrame { lines, .. } = frame {
                    for line in &lines.items {
                        res.insert(line.id.clone(), line);
                    }
                }
            }
        }
        res
    }

    pub fn get_passenger_stop_assignments(&self) -> Vec<&PassengerStopAssignment> {
        let mut res = Vec::new();
        for composite_frame in &self.data_objects.items {
            for frame in &composite_frame.frames.items {
                if let Frame::ServiceFrame {
                    stop_assignments, ..
                } = frame
                {
                    for item in &stop_assignments.items {
                        res.push(item);
                    }
                }
            }
        }
        res.sort_by_key(|e| e.order);
        res
    }

    pub fn get_journey_patterns(&self) -> Vec<&ServiceJourneyPattern> {
        let mut res = Vec::new();
        for composite_frame in &self.data_objects.items {
            for frame in &composite_frame.frames.items {
                if let Frame::ServiceFrame {
                    journey_patterns, ..
                } = frame
                {
                    res.extend(&journey_patterns.items);
                }
            }
        }
        res
    }

    /// Gets defined [`ServiceLink`]s
    pub fn get_service_links(&self) -> Vec<&ServiceLink> {
        self.data_objects
            .items
            .iter()
            .flat_map(|composite_frame| &composite_frame.frames.items)
            .filter_map(|frame| match frame {
                Frame::ServiceFrame { service_links, .. } => Some(&service_links.items),
                _ => None,
            })
            .flatten()
            .collect::<Vec<_>>()
    }
}

impl ReferenceResolver<UicOperatingPeriod> for PublicationDelivery {
    fn resolve(&self, reference: &TypedRef<UicOperatingPeriod>) -> Option<&UicOperatingPeriod> {
        for composite_frame in &self.data_objects {
            for frame in &composite_frame.frames {
                if let Frame::ServiceCalendarFrame {
                    service_calendar, ..
                } = frame
                {
                    for period in &service_calendar.operating_periods {
                        if period.id == reference.reference {
                            return Some(period);
                        }
                    }
                }
            }
        }
        None
    }
}

impl ReferenceResolver<DayType> for PublicationDelivery {
    fn resolve(&self, reference: &TypedRef<DayType>) -> Option<&DayType> {
        for composite_frame in &self.data_objects {
            for frame in &composite_frame.frames {
                if let Frame::ServiceCalendarFrame {
                    service_calendar, ..
                } = frame
                {
                    for day_type in &service_calendar.day_types {
                        if day_type.id == reference.reference {
                            return Some(day_type);
                        }
                    }
                }
            }
        }
        None
    }
}

impl ReferenceResolver<Operator> for PublicationDelivery {
    fn resolve(&self, reference: &TypedRef<Operator>) -> Option<&Operator> {
        for composite_frame in &self.data_objects {
            for frame in &composite_frame.frames {
                if let Frame::ResourceFrame { organisations, .. } = frame {
                    for operator in organisations {
                        if operator.id == reference.reference {
                            return Some(operator);
                        }
                    }
                }
            }
        }
        None
    }
}

impl ReferenceResolver<TariffZone> for PublicationDelivery {
    fn resolve(&self, reference: &TypedRef<TariffZone>) -> Option<&TariffZone> {
        for composite_frame in &self.data_objects {
            for frame in &composite_frame.frames {
                if let Frame::ServiceFrame {
                    tariff_zones: Some(tariff_zones),
                    ..
                } = frame
                {
                    for tariff_zone in tariff_zones {
                        if tariff_zone.id == reference.reference {
                            return Some(tariff_zone);
                        }
                    }
                }
            }
        }
        None
    }
}

impl ReferenceResolver<ScheduledStopPoint> for PublicationDelivery {
    fn resolve(&self, reference: &TypedRef<ScheduledStopPoint>) -> Option<&ScheduledStopPoint> {
        for composite_frame in &self.data_objects {
            for frame in &composite_frame.frames {
                if let Frame::ServiceFrame {
                    scheduled_stop_points,
                    ..
                } = frame
                {
                    for scheduled_stop_point in scheduled_stop_points {
                        if scheduled_stop_point.id == reference.reference {
                            return Some(scheduled_stop_point);
                        }
                    }
                }
            }
        }
        None
    }
}

impl ReferenceResolver<StopPlace> for PublicationDelivery {
    fn resolve(&self, reference: &TypedRef<StopPlace>) -> Option<&StopPlace> {
        for composite_frame in &self.data_objects {
            for frame in &composite_frame.frames {
                if let Frame::SiteFrame { stop_places, .. } = frame {
                    for stop_place in stop_places {
                        if stop_place.id == reference.reference {
                            return Some(stop_place);
                        }
                    }
                }
            }
        }
        None
    }
}

impl ReferenceResolver<Direction> for PublicationDelivery {
    fn resolve(&self, reference: &TypedRef<Direction>) -> Option<&Direction> {
        for composite_frame in &self.data_objects {
            for frame in &composite_frame.frames {
                if let Frame::ServiceFrame { directions, .. } = frame {
                    for direction in directions {
                        if direction.id == reference.reference {
                            return Some(direction);
                        }
                    }
                }
            }
        }
        None
    }
}

impl ReferenceResolver<Line> for PublicationDelivery {
    fn resolve(&self, reference: &TypedRef<Line>) -> Option<&Line> {
        for composite_frame in &self.data_objects {
            for frame in &composite_frame.frames {
                if let Frame::ServiceFrame { lines, .. } = frame {
                    for line in lines {
                        if line.id == reference.reference {
                            return Some(line);
                        }
                    }
                }
            }
        }
        None
    }
}

impl ReferenceResolver<ServiceLink> for PublicationDelivery {
    fn resolve(&self, reference: &TypedRef<ServiceLink>) -> Option<&ServiceLink> {
        for composite_frame in &self.data_objects {
            for frame in &composite_frame.frames {
                if let Frame::ServiceFrame { service_links, .. } = frame {
                    for service_link in service_links {
                        if service_link.id == reference.reference {
                            return Some(service_link);
                        }
                    }
                }
            }
        }
        None
    }
}

impl ReferenceResolver<ServiceJourneyPattern> for PublicationDelivery {
    fn resolve(
        &self,
        reference: &TypedRef<ServiceJourneyPattern>,
    ) -> Option<&ServiceJourneyPattern> {
        for composite_frame in &self.data_objects {
            for frame in &composite_frame.frames {
                if let Frame::ServiceFrame {
                    journey_patterns, ..
                } = frame
                {
                    for journey_pattern in journey_patterns {
                        if journey_pattern.id == reference.reference {
                            return Some(journey_pattern);
                        }
                    }
                }
            }
        }
        None
    }
}

impl ReferenceResolver<StopPointInJourneyPattern> for PublicationDelivery {
    fn resolve(
        &self,
        reference: &TypedRef<StopPointInJourneyPattern>,
    ) -> Option<&StopPointInJourneyPattern> {
        for composite_frame in &self.data_objects {
            for frame in &composite_frame.frames {
                if let Frame::ServiceFrame {
                    journey_patterns, ..
                } = frame
                {
                    for journey_pattern in journey_patterns {
                        for stop_point in &journey_pattern.points_in_sequence {
                            if stop_point.id == reference.reference {
                                return Some(stop_point);
                            }
                        }
                    }
                }
            }
        }
        None
    }
}
