We need a device monitoring service that checks if a list of network devices is alive. 
---

- [x] **Node.js** backend service.
- [x] Provide a short reply to your boss.

### Calling devices

- [x] **It needs to support REST**
- [x] **It needs to support gRPC**
- [/] Scheduling - retries, logging. Some devices are behind unstable networks, we don’t want false alarms.

### Endpoints

- [/] /Diagnostics for retrieval of the diagnostics data (HW, SW, FW version, status, checksum)
- [/] /Health GET capabilities the device supports (REST/gRPC), alive boolean
- [POST] /Device - POST PUT DELETE GET
- [ ] /Device/:url/Status - GET the latest status of said device

### Data

- [/] Save device identities, status, etc stored in the Postgres database for offline inspection
- [x] Device table
- [ ] Status table, status, timestamp
- [x] Diagnostics table

### Gold Star 

- [ ] Integrate the server for the devices with an external checksum generator binary executable for the diagnostics data.

### Note

Important note: It must be paired with the PoC life-cycle to get valid test
results. Testing the whole thing must be easy! 

### Deployment

Deploy to different operating systems. Must be able to get it up and running quick and easy!


