# TODO

## Implementation steps

1. [x] Setup database
    1. [x] Docker Compose setup
    2. [x] Create tables from CISJR data using migration
2. [x] CISJR data import
3. [ ] Import external locations
   1. [x] IDOL
   2. [x] Karlovarský kraj
   3. [x] Královéhradecký kraj
   4. [x] Ústecký kraj
   5. [x] PID
   6. [x] Jihočeský kraj
   7. [x] Moravskoslezský kraj
   8. [x] Plzeňský kraj
   9. [ ] Pardubický kraj
   10. [ ] Olomoucký kraj
   11. [ ] Jihomoravský kraj
   12. [ ] IDZK
   13. [ ] Kraj Vysočina (awaiting for license information or publication in Národní katalog dat)
4. [ ] Create endpoint to get stops in certain area
5. [ ] Begin web UI development
   1. [ ] Show location of stops
   2. [ ] Basic logic
      1. [ ] Current mode selection (view, move stop, ...)
6. [ ] Create endpoint to get next line to map
7. [ ] Show next line to map and its details in UI
8. [ ] Create endpoint for locating line stop
9. [ ] Implement locating behavior in UI

## Other

- [ ] Extract URL -> Bytes part to own method
- [ ] Create common import error
- [x] Use ServiceLink to get distances between stops in CISJR data
  1. [x] Remove column `cisjr_bus_sequence_stops.t_from_previous`, which currently does not have any value
  2. [x] Create table `cisjr_bus_stop_distances(line, from, to, distance)` including constrains  
  3. [x] Populate it with values
