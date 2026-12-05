[![tests](https://github.com/redengin/enmesh/actions/workflows/tests.yml/badge.svg)](https://github.com/redengin/enmesh/actions/workflows/tests.yml)

What is Enmesh?
================================================================================
Enmesh is an all Rust implementation for [Mesh LoRa](https://github.com/redengin/enmesh/wiki/RFC-Process#mesh-lora) - an alternative to [MeshTastic][1] and [MeshCore][2].

### Demonstration of Mesh LoRa - https://redengin.github.io/enmesh/
The demonstration demonstrates how Mesh LoRa nodes evolve *shards* to overcome
LoRa channel congestion and how *shards* communicate with each other toward
consensus of the mesh.

#### Mesh LoRa is being designed per our [RFC Process](https://github.com/redengin/enmesh/wiki/RFC-Process).
* [RFC Mesh LoRa](https://github.com/redengin/enmesh/wiki/RFC-%E2%80%90-Mesh-LoRa)
* [RFC Mesh LoRa Anonymity](https://github.com/redengin/enmesh/wiki/RFC-%E2%80%90-Mesh-LoRa-Anonymity)
* [RFC Mesh LoRa Network Protocol](https://github.com/redengin/enmesh/wiki/RFC-%E2%80%90-Mesh-LoRa-Network-Protocol)
* [RFC Mesh LoRa RF Protocol](https://github.com/redengin/enmesh/wiki/RFC-%E2%80%90-Mesh-LoRa-RF-Protocol)

### Suported Boards ([see flashing instructions](./firmware/boards/README.md))

<!-- FIXME compile to webml
### What does Enmesh firmware look like?
You can run a demonstration - [see enmesh UX demo](./firmware/enmesh/README.md). -->

<table>
<thead>
<tr> <th>Board</th> <th>LoRa</th> <th>BLE</th> <th>WiFi</th> <th>GPS</th> <th>Sensors</th> </tr>
</thead>
<tbody>
<tr>
  <td><a href="https://heltec.org/project/wifi-lora-32-v3/">Heltec WiFi LoRa 32 v3</a> </td>
  <td> <span style="color:green">In-Work</span> </td>
  <td> <span style="color:green">Tested</span> </td>
  <td> <span style="color:green">In-Work</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
</tr>
<tr>
  <td><a href="https://heltec.org/project/wifi-lora-32-v4/">Heltec WiFi LoRa 32 v4</a> </td>
  <td> <span style="color:green">In-Work</span> </td>
  <td> <span style="color:green">Tested</span> </td>
  <td> <span style="color:green">In-Work</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
</tr>
<tr>
  <td><a href="https://heltec.org/project/wireless-stick-lite-v2/">Heltec Wireless Stick v2</a> </td>
  <td> <span style="color:green">In-Work</span> </td>
  <td> <span style="color:blue">Not Tested</span> </td>
  <td> <span style="color:blue">Not Tested</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
</tr>
<tr>
  <td><a href="https://heltec.org/project/wireless-stick-lite-v3/">Heltec Wireless Stick v3</a> </td>
  <td> <span style="color:red">Incomplete</span> </td>
  <td> <span style="color:blue">Not Tested</span> </td>
  <td> <span style="color:green">In-Work</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
</tr>
<tr>
  <td><a href="https://heltec.org/project/wireless-stick-lite-v3/">Heltec Wireless Stick v3</a> </td>
  <td> <span style="color:green">In-Work</span> </td>
  <td> <span style="color:blue">Not Tested</span> </td>
  <td> <span style="color:green">In-Work</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
</tr>
<tr>
  <td><a href="https://heltec.org/project/wireless-tracker/">Heltec Wireless Tracker</a> </td>
  <td> <span style="color:green">In-Work</span> </td>
  <td> <span style="color:blue">Not Tested</span> </td>
  <td> <span style="color:green">In-Work</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
</tr>
<tr>
  <td><a href="https://heltec.org/project/wireless-paper/">Heltec Wireless Paper</a> </td>
  <td> <span style="color:green">In-Work</span> </td>
  <td> <span style="color:green">Tested</span> </td>
  <td> <span style="color:green">In-Work</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
  <td> <span style="color:yellow">TODO</span> </td>
</tr>
</tbody>
</table>

* [TODO] support for NRF52 platforms

<!-- REFERENCES -->
[1]: https://meshtastic.org/
[2]: https://meshcore.io