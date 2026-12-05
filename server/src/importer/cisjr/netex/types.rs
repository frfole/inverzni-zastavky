use chrono::{NaiveDateTime, NaiveTime};
use serde::Deserialize;
use std::marker::PhantomData;

// Source: https://portal.cisjr.cz/pub/netex/CISJR_NeTEx.pdf

/// Generic reference to something
#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct Ref {
    /// ID of the referenced stuff
    #[serde(rename = "@ref")]
    pub reference: String,
    /// Version of the reference
    #[serde(rename = "@version")]
    pub version: Version,
}

/// Generic reference to some object
#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct TypedRef<T> {
    /// ID of the referenced stuff
    #[serde(rename = "@ref")]
    pub reference: String,
    /// Version of the reference
    #[serde(rename = "@version")]
    pub version: Version,
    /// Class name of the referenced data
    #[serde(rename = "@nameOfRefClass")]
    pub name_of_ref_class: Option<String>,
    #[serde(skip)]
    phantom: PhantomData<T>,
}

/// Represents a list of elements, not necessary ordered
#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct TypedList<T> {
    /// ID of the list
    #[serde(rename = "@id")]
    pub id: Option<String>,
    /// Items in the list
    #[serde(rename = "$value")]
    pub items: Vec<T>,
}

/// Represents a version
pub type Version = Option<i32>;

/// Represents the root of the document
#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct PublicationDelivery {
    #[serde(rename = "@xmlns:xsi")]
    pub xmlns_xsi: String,
    #[serde(rename = "@xmlns:xsd")]
    pub xmlns_xsd: String,
    #[serde(rename = "@version")]
    pub version: Version,
    #[serde(rename = "@xmlns")]
    pub xmlns: String,
    #[serde(rename = "@schemaLocation")]
    pub xmlns_schema_location: String,
    /// Time at which the schedule was publicated
    pub publication_timestamp: NaiveDateTime,
    /// Identifier of system requesting data
    pub participant_ref: String,
    #[serde(rename = "dataObjects")]
    pub data_objects: TypedList<CompositeFrame>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct CompositeFrame {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub type_of_frame_ref: Ref,
    #[serde(rename = "codespaces")]
    pub codespaces: TypedList<Codespace>,
    pub frame_defaults: FrameDefaults,
    #[serde(rename = "frames")]
    pub frames: TypedList<Frame>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct Codespace {
    #[serde(rename = "@id")]
    pub id: String,
    pub xmlns: String,
    pub xmlns_url: String,
    pub description: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct FrameDefaults {
    pub default_locale: Option<DefaultLocale>,
    pub default_codespace_ref: Option<Ref>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct DefaultLocale {
    pub time_zone: String,
    pub default_language: String,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "PascalCase",
    deny_unknown_fields
)]
pub enum Frame {
    ResourceFrame {
        #[serde(rename = "@id")]
        id: String,
        #[serde(rename = "@version")]
        version: Version,
        type_of_frame_ref: Ref,
        frame_defaults: FrameDefaults,
        #[serde(rename = "organisations")]
        organisations: TypedList<Operator>,
    },
    /// Contains information about days, when the timetable is in effect.
    ServiceCalendarFrame {
        #[serde(rename = "@id")]
        id: String,
        #[serde(rename = "@version")]
        version: Version,
        type_of_frame_ref: Ref,
        frame_defaults: FrameDefaults,
        service_calendar: ServiceCalendar,
    },
    /// Contains information about used places.
    SiteFrame {
        #[serde(rename = "@id")]
        id: String,
        #[serde(rename = "@version")]
        version: Version,
        type_of_frame_ref: Ref,
        frame_defaults: FrameDefaults,
        #[serde(rename = "stopPlaces")]
        stop_places: TypedList<StopPlace>,
    },
    /// Contains available routes (sequence of stops).
    ServiceFrame {
        #[serde(rename = "@id")]
        id: String,
        #[serde(rename = "@version")]
        version: Version,
        type_of_frame_ref: Ref,
        frame_defaults: FrameDefaults,
        #[serde(rename = "directions")]
        directions: TypedList<Direction>,
        #[serde(rename = "lines")]
        lines: TypedList<Line>,
        #[serde(rename = "scheduledStopPoints")]
        scheduled_stop_points: TypedList<ScheduledStopPoint>,
        #[serde(rename = "serviceLinks")]
        service_links: TypedList<ServiceLink>,
        #[serde(rename = "tariffZones")]
        tariff_zones: Option<TypedList<TariffZone>>,
        #[serde(rename = "stopAssignments")]
        stop_assignments: TypedList<PassengerStopAssignment>,
        #[serde(rename = "journeyPatterns")]
        journey_patterns: TypedList<ServiceJourneyPattern>,
    },
    TimetableFrame {
        #[serde(rename = "@id")]
        id: String,
        #[serde(rename = "@version")]
        version: Version,
        type_of_frame_ref: Ref,
        frame_defaults: FrameDefaults,
        #[serde(rename = "vehicleJourneys")]
        vehicle_journeys: TypedList<ServiceJourney>,
    },
}

/// Represents an operator.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct Operator {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    /// Identification number of the operator.
    pub public_code: i32,
    /// Legal name of the operator.
    pub legal_name: String,
    pub contact_details: ContactDetails,
    pub organisation_type: OrganisationType,
    pub address: Address,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct ContactDetails {
    pub email: String,
    pub phone: String,
    pub url: String,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum OrganisationType {
    Operator,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct Address {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub address_line_1: String,
}

/// Holds information about days used in timetables.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct ServiceCalendar {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    #[serde(rename = "dayTypes")]
    pub day_types: TypedList<DayType>,
    #[serde(rename = "operatingPeriods")]
    pub operating_periods: TypedList<UicOperatingPeriod>,
    #[serde(rename = "dayTypeAssignments")]
    pub day_type_assignments: TypedList<DayTypeAssignment>,
}

/// Represents type of day (workday, ...)
#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct DayType {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
}

/// Represents a set of days encoded as a string of 1s and 0s.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct UicOperatingPeriod {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub from_date: NaiveDateTime,
    pub to_date: NaiveDateTime,
    pub valid_day_bits: String, // TODO: use better type
}

/// Maps [`DayType`] to [`UicOperatingPeriod`].
#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct DayTypeAssignment {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    #[serde(rename = "@order")]
    pub order: i32,
    pub operating_period_ref: TypedRef<UicOperatingPeriod>,
    #[serde(rename = "DayTypeRef")]
    pub day_type: TypedRef<DayType>,
    #[serde(rename = "isAvailable")]
    pub is_available: bool,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct StopPlace {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    /// Name of the stop place.
    pub name: String,
    /// List of available facilities
    #[serde(rename = "facilities")]
    pub facilities: Option<TypedList<SiteFacilitySet>>,
    /// Available transport modes at the place.
    pub other_transport_modes: Option<OtherTransportModes>,
    pub stop_place_type: StopPlaceType,
    pub weighting: Option<Weighting>,
    /// Indicates whatever the place is border crossing. If [`None`], false should be assumed.
    pub border_crossing: Option<bool>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct SiteFacilitySet {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub access_facility_list: Option<AccessFacilityList>,
    pub catering_facility_list: Option<CateringFacilityList>,
    pub sanitary_facility_list: Option<SanitaryFacilityList>,
    pub accessibility_info_facility_list: Option<AccessibilityInfoFacilityList>,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum AccessFacilityList {
    LowFloorAccess,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum CateringFacilityList {
    Bistro,
    Snacks,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum SanitaryFacilityList {
    Toilet,
    WheelChairAccessToilet,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum AccessibilityInfoFacilityList {
    DisplaysForVisuallyImpaired,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum OtherTransportModes {
    Rail,
    Metro,
    Bus,
    #[serde(rename = "rail bus")]
    RailBus,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum StopPlaceType {
    #[serde(rename = "other")]
    Other,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum Weighting {
    InterchangeAllowed,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct Direction {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub direction_type: DirectionType,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum DirectionType {
    Outbound,
    Inbound,
}

/// Contains basic information about line (name, code, operator).
#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct Line {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub valid_between: ValidBetween,
    #[serde(rename = "keyList")]
    pub key_list: TypedList<KeyValue>,
    /// Name of the line
    pub name: String,
    pub short_name: String,
    pub transport_mode: TransportMode,
    /// Should be 6-digit code, that uniquely identifies line.
    pub public_code: i32,
    /// Main operator.
    pub operator_ref: TypedRef<Operator>,
    #[serde(rename = "additionalOperators")]
    pub additional_operators: Option<TypedList<TypedRef<Operator>>>,
    #[serde(rename = "noticeAssignments")]
    pub notice_assignments: Option<TypedList<NoticeAssignment>>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct ValidBetween {
    pub from_date: NaiveDateTime,
    pub to_date: NaiveDateTime,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct KeyValue {
    pub key: String,
    pub value: String,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum TransportMode {
    Bus,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct NoticeAssignment {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    #[serde(rename = "@order")]
    pub order: i32,
    #[serde(rename = "keyList")]
    pub key_list: Option<TypedList<KeyValue>>,
    pub notice: Notice,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct Notice {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub text: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct ScheduledStopPoint {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    /// Name of the stop point.
    pub name: String,
    pub location: String, // TODO: what type
    /// Tariff zones of the stop point.
    #[serde(rename = "tariffZones")]
    pub tariff_zones: Option<TypedList<TypedRef<TariffZone>>>,
}

/// Represents a relation (distance) between two [`ScheduledStopPoint`]s.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct ServiceLink {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub distance: i32,
    pub from_point_ref: TypedRef<ScheduledStopPoint>,
    pub to_point_ref: TypedRef<ScheduledStopPoint>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct TariffZone {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub name: String,
}

/// Maps [`ScheduledStopPoint`] to [`StopPlace`].
#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct PassengerStopAssignment {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    #[serde(rename = "@order")]
    pub order: i32,
    pub scheduled_stop_point_ref: TypedRef<ScheduledStopPoint>,
    pub stop_place_ref: TypedRef<StopPlace>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct ServiceJourneyPattern {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    #[serde(rename = "keyList")]
    pub key_list: Option<TypedList<KeyValue>>,
    /// Identifies [`Line`] for which the pattern is.
    pub route_view: RouteView,
    pub direction_ref: TypedRef<Direction>,
    #[serde(rename = "pointsInSequence")]
    pub points_in_sequence: TypedList<StopPointInJourneyPattern>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct RouteView {
    #[serde(rename = "@id")]
    pub id: String,
    pub line_ref: TypedRef<Line>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct StopPointInJourneyPattern {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    #[serde(rename = "@order")]
    pub order: i32,
    pub scheduled_stop_point_ref: TypedRef<ScheduledStopPoint>,
    pub onward_service_link_ref: Option<TypedRef<ServiceLink>>,
    pub flexible_point_properties: Option<FlexiblePointProperties>,
    #[serde(rename = "noticeAssignments")]
    pub notice_assignments: Option<TypedList<NoticeAssignment>>,
    pub booking_arrangements: Option<BookingArrangements>,
    pub request_stop: Option<bool>,
    pub for_alighting: Option<bool>,
    pub for_boarding: Option<bool>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct FlexiblePointProperties {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub may_be_skipped: bool,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct BookingArrangements {
    pub booking_methods: BookingMethods,
    pub booking_access: BookingAccess,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum BookingMethods {
    CallOffice,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum BookingAccess {
    Public,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct ServiceJourney {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub valid_between: ValidBetween,
    pub name: String,
    pub transport_mode: TransportMode,
    #[serde(rename = "noticeAssignments")]
    pub notice_assignments: Option<TypedList<NoticeAssignment>>,
    #[serde(rename = "dayTypes")]
    pub day_types: TypedList<TypedRef<DayType>>,
    pub service_journey_pattern_ref: TypedRef<ServiceJourneyPattern>,
    pub operator_ref: Option<TypedRef<Operator>>,
    #[serde(rename = "passingTimes")]
    pub passing_times: TypedList<TimetabledPassingTime>,
    #[serde(rename = "facilities")]
    pub facilities: Option<TypedList<ServiceFacilitySet>>,
    pub flexible_service_properties: Option<FlexibleServiceProperties>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct TimetabledPassingTime {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub stop_point_in_journey_pattern_ref: TypedRef<StopPointInJourneyPattern>,
    pub departure_time: Option<NaiveTime>,
    pub arrival_time: Option<NaiveTime>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct ServiceFacilitySet {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub mobility_facility_list: Option<MobilityFacilityList>,
    pub service_reservation_facility_list: Option<ServiceReservationFacilityList>,
    pub catering_facility_list: Option<CateringFacilityList>,
    pub luggage_carriage_facility_list: Option<LuggageCarriageFacilityList>,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum MobilityFacilityList {
    LowFloor,
    #[serde(rename = "lowFloor unaccompaniedMinorAssistance")]
    LowFloorUnaccompaniedMinorAssistance,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum ServiceReservationFacilityList {
    ReservationsPossible,
    ReservationsCompulsory,
}

#[derive(Deserialize, Debug)]
#[serde(
    rename_all_fields = "PascalCase",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum LuggageCarriageFacilityList {
    CyclesAllowed,
    BaggageStorage,
    #[serde(rename = "baggageStorage cyclesAllowed")]
    BaggageStorageCyclesAllowed,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "PascalCase", deny_unknown_fields)]
pub struct FlexibleServiceProperties {
    #[serde(rename = "@id")]
    pub id: String,
    #[serde(rename = "@version")]
    pub version: Version,
    pub cancellation_possible: bool,
    pub booking_methods: BookingMethods,
    pub booking_access: BookingAccess,
    pub booking_note: String,
}
