```figlet-bloody
 ███▄ ▄███▓ ▄▄▄        ██████  ██░ ██ 
▓██▒▀█▀ ██▒▒████▄    ▒██    ▒ ▓██░ ██▒
▓██    ▓██░▒██  ▀█▄  ░ ▓██▄   ▒██▀▀██░
▒██    ▒██ ░██▄▄▄▄██   ▒   ██▒░▓█ ░██ 
▒██▒   ░██▒ ▓█   ▓██▒▒██████▒▒░▓█▒░██▓
░ ▒░   ░  ░ ▒▒   ▓▒█░▒ ▒▓▒ ▒ ░ ▒ ░░▒░▒
░  ░      ░  ▒   ▒▒ ░░ ░▒  ░ ░ ▒ ░▒░ ░
░      ░     ░   ▒   ░  ░  ░   ░  ░░ ░
       ░         ░  ░      ░   ░  ░  ░
                                      
```
**M**eshtastic **A**ccess **SH**ell is a egui powered frontend for [YAMS](https://git.volkor.me/Volkor/yams), a meshtastic statistics/tracking server.


## Yapping

Inspired slightly by [MeshInfo](https://github.com/MeshAddicts/meshinfo), MeshSense, Meshview, Liamcottle's map, and many others.

I was unhappy with all of these in some way. They're really good for getting a awesome overview. but I'm a bit of a whore for nice stats and data.
This project serves as all that + a full historical backend of a meshtastic network.

I originally wrote this to be a full meshtastic client, to control and log one node.
But the much easier solution is to load MQTT messages and parse them for logging. Much easier, and better support for multiple nodes.
So I split the frontend and backend into two projects, MASH and YAMS. (haha because mashed yams)
And honestly, I just sorta want a 'community dashboard' for my local area.

## What it does (currently)

- Show you how many bugs I can fit into a single application.
- Lets you see raw nodeinfo as ugly as possible
- A half working tiling UI.

## What it doesn't (currently)

- [ ] Node List
  - [ ] Long/Short names (with colour matching the app)
  - [ ] All the other details I guess
  - [ ] Nice relative 'n' minutes ago last heard.
  - [ ] Clickable node name to bring up full node information.
  - [ ] Coloured 24h activity/messages per hour or whatever.

- [ ] Node Information
  - [ ] Map of location history
  - [ ] Map of direct neighbours (obtained with traceroute tracking)
    - [ ] Show live messages & paths/connections (flash on packets)
      - [ ] Can we make a nice heywhatsthat path showing the elevation/line of sight image (stolen from liamcottle's site)
  - [ ] All the cool info that a node usually has
  - [ ] Graphs for all the possible stats (Power/Voltage, Environmental sensors, Neighbours SNR)
  - [ ] Full history of packets from/to specified node
  - [ ] Graphs of packets over time, see how active a node is over a month or whatever.... or see when it goes down/becomes unreachable.
  - [ ] Graphs of 'hops away', how many hops away does a specific (selectable) node hear it?
  - [ ] Track node name changes

- [ ] Node Map
  - [ ] Colour Settings
    - [ ] Colour by Channel
    - [ ] Colour by Last Heard (fade out?)
    - [ ] Colour by activity
    - [ ] Colour by stock meshtastic colour
    - [ ] Colour by MQTT feeder or not
  - [ ] Ability to show node connections (traceroutes/neighbourinfo)
  - [ ] Ability to show sensor data without needing to click on it (weather station overview thing)
  - [ ] Guess location based on neighbours for nodes without GPS?
  - [ ] Use a good map, showing topographical contours and such
  - [ ] Queue up traceroutes on nodes to build up map (requires being able to control a meshtastic node)
    - This adds a LOT of meshspam, so best to have it be careful

- [ ] Mesh Graph (like meshview) to show connections between nodes cleanly.

- [ ] Stats Page
  - [ ] Total Nodes
  - [ ] Total Active Nodes
  - [ ] Total Packets
  - [ ] New Nodes (today/weekly/monthly)
  - [ ] Overall ChUtil/AirUtilTX
  - [ ] MQTT Feeder Nodes
  - [ ] Data sent over LoRA
  - [ ] Packet Type graph
  - [ ] Loudest Nodes
    - [ ] 'top traffic' from meshview, snitch on the bad nodes txing all the time.

- [ ] Live firehose of mesh packets, helpful for debugging.

- [ ] 'Single Node' support, with support for meshtastic's Rust library.
  - [ ] Network
  - [ ] Serial (you could just pipe this to a network. its compatible)
  - [ ] Bluetooth (yikes.)

## Installation

1. `git clone`
2. `cargo run`

make sure the server is working. see `config.toml` for the API Endpoint.

## Documentation & Support

make a pr for `/docs` or a wiki i guess.

## Contributing

if it works, make a pr.

## License

AGPL - don't be a dick, keep it open source.

## Credits

- Audron - without him babying me through every little rust issue, this wouldn't exist.  
- Current me
- Past me for writing this down
- Future me for finishing the project???
- You for even reading this far.... hell even opening the page.
