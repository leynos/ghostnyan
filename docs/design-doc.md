# Ghost Nyan

## Game system design, version 0.1

### 1. Identity and design intent

Ghost Nyan is a single-player, turn-based tactical RPG about a small cell of
adult catgirl operatives working through a decaying, corporate-controlled New
York. Its principal spaces are inhabited tenements, service tunnels, rooftops,
workshops, elevated transport infrastructure and repurposed industrial
buildings.

The player normally deploys four operatives from a persistent roster of eight
to twelve. Larger operations occasionally allow six. Individual characters
matter, but the squad wins through coordination rather than one protagonist
acquiring enough levels to disregard the opposition.

The central decision is:

**How much capability do you commit now, and what do you preserve for the
enemy’s response?**

Movement, attacks, preparation, medical assistance, machinery interaction and
reactions compete for the same action budget. Powerful equipment also generates
heat. Position determines which components you can hit, which sensors can find
you, and which routes remain available.

The environments are functional spaces. A boiler supplies heat to occupied
flats. A loader moves barricades as well as attacking people. A communications
cabinet connects cameras, doors and corporate patrols. Destroying something can
solve an immediate problem while creating another.

All numerical values below are initial prototype parameters, not claims of
established balance.

#### What the references contribute

| Reference             | Retained principle                                                                                                         | Deliberate change                                                                                                                              |
| --------------------- | -------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| **Wachenröder**       | Freely combine actions; choose attack output; manage heat; exploit facing; convert unused actions into cooling. [W]        | Use 100 AP, explicit thermal thresholds and selectable power settings rather than a timing-based charging interaction.                         |
| **Front Mission 1st** | Build equipment around constraints; disable dangerous components; use support and resupply; adapt loadouts to terrain. [F] | Apply component damage to weapons and exosuit systems without treating human bodies as interchangeable vehicle parts.                          |
| **Laser Squad**       | Budget preparation, opportunity fire, directional protection, asymmetric objectives and evidence-based inference. [L]      | Make information leakage part of the simulation, not an accidental consequence of hearing the other player’s sound effects.                    |
| **Sabre Team**        | Small persistent roster, encumbrance, detailed action costs, interrupt movement and actual hostage extraction. [S]         | Remove interface penalties and selection-dependent grenade behaviour. Inspecting a map or changing the selected character never advances time. |

These influences support three connected forms of play: infiltrating to
establish favourable conditions, conducting short and consequential
engagements, and extracting people or material before the situation becomes
unsustainable.

Stealth should improve the available choices. It should not become a separate
game that ends permanently when someone fires a weapon.

### 2. The action economy

#### Round structure

Each round contains a **player phase**, an **enemy phase**, and an
**environment step**.

At the beginning of its faction’s phase, each combatant receives **100 action
points**. Previous reaction reserves expire, cooling occurs, and applicable
status effects update. AP never accumulates across rounds.

During the player phase, the player can switch freely between operatives. An
operative may move, another may open a route, and the first may continue moving
through it. Selecting another character does not end an activation.

At phase end, each operative allocates remaining AP between a **reaction
reserve** and **rest**. Rest spends AP on cooling. Reserved AP remains
available during the opposing phase.

The environment step advances announced processes such as flooding, ventilation
cycles, moving platforms and reinforcement arrivals. Entering an already active
hazard still has an immediate effect.

#### Starting action costs

| Action                                      | Baseline cost   |
| ------------------------------------------- | --------------: |
| Walk one orthogonal / diagonal tile         | 4 / 6 AP        |
| Sneak one orthogonal / diagonal tile        | 6 / 9 AP        |
| Rotate 45 degrees                           | 1 AP            |
| Open or close an ordinary door              | 4 AP            |
| Change readied weapon / reload              | 6 / 12 AP       |
| Snapshot / aimed shot / burst               | 20 / 30 / 30 AP |
| Deliberately target a component             | +10 AP          |
| Use a standard medical or utility item      | 25 AP           |
| Complete a standard hostile-device override | 40 AP           |
| Vent the cooling system                     | 25 AP           |
| Traverse a standard ladder or climbing link | 20 AP           |

Weapon profiles and equipment can alter these costs, but the interface always
displays the complete price, including necessary rotation.

A sprint costs less per tile, initially 3 AP orthogonally and 5 diagonally, but
commits the operative to a movement-only phase: no attacks or attacking
reactions until their next faction phase. This declaration must occur before
any attack. Sprinting helps with extraction and repositioning without becoming
a free addition to every offensive sequence.

Diagonal movement cannot cut through blocked corners. Stairs, ladders, windows,
gaps and lifts use explicit traversal connections between floors.

#### Encumbrance

Every frame has a comfortable payload and a hard payload limit.

Exceeding the comfortable payload increases movement and climbing costs.
Exceeding the hard limit makes the loadout invalid. Weight does not also reduce
the AP pool: one burden should not silently impose two overlapping penalties.

This preserves the clarity of “everyone has 100 AP” while allowing a lightly
equipped scout and an armoured breacher to spend those points very differently.

Carrying a casualty counts as a substantial temporary payload. The extraction
preview must account for it.

### 3. Reactions: spend the turn you saved

An operative may reserve up to **40 AP**. Presets suggest useful amounts, but
the player can choose an exact value.

A reaction requires an eligible trigger, sufficient reserved AP, suitable
facing, and the necessary information. There is no separate percentage roll to
determine whether the game grants permission to react.

An operative receives at most **one interrupt window per opposing phase**.
Within that window, they may perform one snapshot and/or one adjacent movement,
paying all associated costs. Alternatively, they may brace for 10 AP, reducing
the next frontal damage packet by 8. Bracing does not stack and expires at the
end of that opposing phase.

Reactions cannot include reloading, hacking, medical treatment or another
complete offensive sequence.

The available policies include holding a firing arc, firing and stepping back,
withdrawing when approached, or bracing against an incoming attack. The player
can automate the policy or request manual control when it triggers.

#### Resolution order

Movement resolves one edge at a time. The mover pays the cost, enters the
destination, and updates visibility and sound. Eligible observers may then
interrupt before the next movement edge.

For an observed attack or interaction, the acting unit pays its AP before an
eligible interrupt resolves. Afterwards, the original action proceeds only if
it remains legal. A cancelled attack loses its committed AP but does not
consume unfired ammunition or generate firing heat.

This makes reactions genuinely interruptive. Moving behind a wall can prevent a
shot; disabling a weapon can stop it firing.

Reaction actions never trigger further reactions. Multiple eligible observers
resolve in an explicit, inspectable priority order rather than through hidden
initiative rolls.

All action spending, including reactions, comes from the same 100-point budget.
A unit that spends everything attacking has bought no insurance.

This retains the appeal of Laser Squad’s opportunity fire and Sabre Team’s
opportunity movement without permitting recursive interrupt chains. [L, S]

### 4. Combat: attack the threat, not necessarily its health bar

#### Accuracy

Ordinary attacks use a visible hit probability:

**Hit chance = Marksmanship + weapon and mode modifiers − range, cover,
obscurity, suppression and targeting penalties.**

Clamp the result between 0% and 100%. Do not secretly adjust it.

Starting modifiers are:

- Aimed shot: **+15 percentage points**.
- Burst: **−10 percentage points**.
- Deliberate component target: **−15 percentage points**.
- Partial cover: **−20 percentage points**.
- Substantial cover with a valid exposed target: **−40 percentage points**.

Complete obstruction prevents the attack. It does not produce an implausible
low-percentage shot through a solid floor.

Attacks against identified units show exact probabilities under the currently
known conditions. Unknown reactions and hidden hazards remain unknown; the
interface must not imply certainty about them.

#### Damage and armour

Use a simple initial damage model:

**Damage = max(0, attack power − max(0, facing armour − penetration)).**

Calculate attack power after the weapon’s output, firing-mode and range
modifiers. Round once before applying armour.

Armour belongs to the struck facing and component. It does not act as a global
defence statistic that mysteriously protects an exposed backpack.

Cover primarily affects whether the attack connects. Physical objects can also
block attacks or suffer structural damage, but they should not provide a second
unexplained damage reduction after already modifying accuracy.

A burst resolves as one abstract damage packet, not several independently
scaling skill bonuses. Initially it deals 150% of the selected output’s attack
power, consumes three rounds and generates twice its normal heat. It cannot
deliberately target a component.

This deliberately avoids reproducing the per-hit progression advantage that the
supplied Front Mission guide describes. [F: Setup Tips]

#### Facing

Units have eight facing directions. Incoming attacks map to front, side or rear
armour sectors.

A starting militia armour profile might provide **10 front, 6 side and 2 rear
armour**. Rear attacks therefore hurt more because protection differs, not
because the game applies an additional arbitrary backstab multiplier.

An attack from above uses the component’s declared upper protection where the
geometry exposes it. Height improves available sight lines; it does not
automatically grant universal bonus damage.

#### Weapon geometry

Weapons fall into three trajectory families.

**Direct weapons** require a clear firing path. Carbines, pistols, beams and
most thrown blades belong here.

**Arcing weapons** can clear low obstacles but require overhead space. Their
previews show the actual permitted trajectory and affected tiles. A ceiling
defeats an arc just as effectively as a wall defeats a straight shot.

**Contact weapons** require adjacency or a declared reach. They offer quiet
attacks, low ammunition dependence and useful component penetration, but
closing the distance remains a real cost.

Guided weapons require a valid sensor lock. Breaking the relevant observation
or network link can defeat targeting without destroying the launcher.

#### Suppression

Bursts can pin an identified organic target with a clear firing path, even when
they fail to inflict damage.

Pinned units suffer −10 percentage points to accuracy and cannot make attacking
interrupts until the end of their next active phase. They can still move, fire
during their phase, use equipment and withdraw. The effect does not stack.

Industrial droids ignore psychological suppression. Their comparable
vulnerabilities are damaged sensors, interrupted commands and heat.

### 5. Heat and output

Each operative’s powered equipment shares a single **rig heat** value from 0 to
100. Swapping weapons does not clear it.

This is an abstraction of the equipment’s common thermal-management burden, not
an attempt to model every joule inside a firearm.

An example coil carbine has three output settings:

| Output   | Attack power | Penetration | Heat per single shot | Signature                      |
| -------- | -----------: | ----------: | -------------------: | ------------------------------ |
| Quiet    | 24           | 2           | 8                    | Low, but detectable            |
| Standard | 32           | 4           | 18                   | Clearly audible nearby         |
| Surge    | 45           | 6           | 35                   | Loud and thermally conspicuous |

Against the example militia’s frontal armour, these settings inflict **16, 26
and 41 damage** respectively before other modifiers.

Against a 60-health target, quiet fire needs four successful frontal hits,
standard fire three, and surge fire two. The higher output saves actions but
consumes thermal headroom.

Against an exposed component, the lower setting may already suffice. Overkill
wastes heat.

#### Thermal thresholds

**0–59: Stable.** No thermal penalty.

**60–79: Hot.** Thermal sensors detect the rig at greater range.

**80–99: Critical.** The rig remains usable, but powered attacks suffer −10
percentage points to accuracy.

**100: Thermal lock.** An action that reaches exactly 100 completes, then locks
heat-generating equipment. Actions that would exceed 100 are illegal.

A locked rig becomes available only at the beginning of its faction phase,
after cooling has reduced heat to 60 or below. Venting during the current phase
cannot immediately bypass the lock.

Movement, rescue, medical assistance and a thermally isolated sidearm remain
available. Overheating should create a tactical problem, not delete the
character from play.

#### Cooling

Baseline passive cooling removes **15 heat** at the beginning of the unit’s
faction phase.

At phase end, every four AP assigned to rest removes one additional heat.
Reserved AP cannot also cool the rig.

Venting costs 25 AP and removes 35 heat, once per faction phase. It creates an
observable plume and a sound event. The player trades concealment and actions
for renewed capacity.

Exposed rain initially adds 5 to passive cooling; designated hot machinery
spaces subtract 5. These modifiers use explicit environmental tags.

#### Signature techniques

Character-specific **Redline techniques** supply Wachenröder-style dramatic
attacks. [W]

A typical technique costs 60 AP and 45 heat. Advanced versions may cost 80 AP
and 60 heat. They obey normal geometry, component and thermal rules.

Their value should come from a distinctive effect, such as breaking a shield
while displacing its carrier, rather than merely multiplying damage against
everything.

No additional ultimate-ability meter is necessary. AP and heat already explain
why the operative cannot repeat the manoeuvre indefinitely.

### 6. Components, frames and equipment

Ordinary infantry have a core health pool and up to three exposed equipment
components: a weapon assembly, a mobility system and a utility pack.

Destroying equipment does not automatically damage the person carrying it.
Component targeting is an alternative to shooting the person, not a disguised
critical-hit system.

A disabled weapon assembly removes its associated attacks. The target can draw
a backup weapon if it carries one.

A damaged mobility system increases movement costs and removes assisted
climbing. Human operatives remain able to move without their exosuit
assistance; a machine whose sole locomotion module fails may become immobile.

A disabled utility pack removes the functions it supplies, such as remote
control, shielding, enhanced sensors or field repair.

Component damage does not spill into the core unless a weapon explicitly has a
penetration or explosive-overflow property.

#### Why disabling is not always optimal

A component attack costs extra AP, carries an accuracy penalty and requires
visibility of that component. A weapon on the far side of an armoured loader
cannot be selected through its chassis.

Some enemies carry backups. Others can repair equipment or complete their
objective without their primary weapon. Spending a precision attack to disable
the gun on a unit carrying stolen evidence might leave the more important
problem untouched.

#### Loadout structure

An operative equips a frame, armour, primary weapon, secondary weapon, sensor
package, utility pack and a small consumable inventory.

Two constraints govern the build: **payload** and **power capacity**. Installed
systems reserve power capacity; action use generates heat. Do not add a battery
resource to every ordinary powered action unless testing establishes a need.

A climbing rig, heavy shield, thermal optic and oversized weapon should not all
fit into the cheapest frame.

A weapon’s tactical identity should survive progression. New equipment offers
combinations of range, penetration, heat, weight, accuracy and utility, rather
than replacing an entire previous tier with strictly better numbers.

Support equipment includes finite medical supplies, coolant, smoke, sensor
decoys, repair kits and ammunition. Passing an item between adjacent allies
uses a direct interaction, not a mandatory drop-and-pick-up ritual.

Field repair can restore a disabled module to partial operation, but consumes
supplies. Full restoration happens between operations.

### 7. Perception, stealth and the building

#### Sight, sound and machine observation

The simulation distinguishes three channels.

**Optical sight** depends on facing, geometry and a discrete light
classification: lit, dim or dark. Illustrative baseline detection distances are
12, 6 and 3 tiles.

**Sound** propagates through an acoustic graph of rooms, openings and
obstructions. An event produces a direction or plausible source region, not an
exact unit marker through three walls.

**Electronic observation** depends on the installed sensor: thermal imaging,
connected cameras, tags and accessible machine networks.

Catgirl operatives’ sensory training and equipment support improved low-light
observation and sound localization. These abilities do not confer sight through
walls or universal immunity to surprise. Other characters can acquire
comparable equipment.

The mechanical light classification must remain independent of display
brightness and artistic post-processing. Raising gamma should make the game
easier to read, not change the simulation.

#### Knowledge belongs to observers

Each faction maintains current observations, last-seen positions and uncertain
contacts.

A door only updates on the tactical map when someone observes it or a connected
sensor reports it. Otherwise, the map shows its last known state. The same rule
applies to a broken window, a moved loader or a destroyed barricade.

This preserves the inference and deception described in the Laser Squad guide
without granting players an omniscient building-management display. [L]

A guard who hears a noise investigates a region. A guard who sees an operative
has a confirmed local contact. Communicating that contact requires a working
link and a communication action; connected cameras can report immediately.

The AI never obtains a unit’s location merely because the player selected it.

#### Alert and disengagement

Local security moves between routine, searching, engaged and containment states.

A sound can trigger a search without revealing the entire squad. A firefight
does not make every enemy know every operative’s position.

Breaking contact removes current targeting information, but enemies retain
last-seen locations and continue searching. Disengagement does not erase their
memory.

Escalation activates a finite, mission-authored response plan. Reinforcements
enter through physical routes, receive warnings before arrival, and do not
materialize in rooms the player just cleared.

#### Environmental systems

The initial simulation needs four connected systems: **power, access, water and
structural state**.

Power controls lights, cameras, powered locks, lifts and selected machinery.
Essential equipment can have separately identified backup power.

Access includes doors, shutters, windows, ladders, stairways and
machine-clearance restrictions.

Water changes movement costs and interacts with explicitly marked electrical
hazards. Conductive hazards affect a defined connected region, not every wet
tile in the level.

Structural state determines whether cover, partitions, platforms and
traversable surfaces remain intact.

These should use discrete states and authored connections rather than an
unrestricted fluid or structural-physics simulation.

A pipe can release a persistent obscuring cloud. A loader can reposition a
barricade. A damaged partition can open a new route. Destroying a stairway can
also make carrying a casualty to extraction much harder.

Major structural failures receive a visible warning interval. Ordinary movement
never produces an unannounced random collapse.

### 8. The squad

Characters have histories, relationships, preferred equipment and bounded
starting aptitudes. Roles arise from training and loadouts rather than rigid
weapon permissions.

**Recon operatives** specialize in observation, quiet movement and route
preparation. Their strongest contribution is reducing uncertainty for the whole
squad. A scout who identifies a patrol and opens a service route has performed
useful work without shooting anyone.

**Breacher operatives** handle shields, contact weapons and structural
obstacles. They can defeat a frontal position, but their payload and heat make
them less suitable for prolonged pursuit.

**Support operatives** control lanes with bursts, smoke and ammunition support.
They make other people’s movement possible rather than existing solely to
maximize damage.

**Systems operatives** manipulate networks and machinery. A hostile-device
override generally costs 40 AP and generates 20 heat, with the target showing
its prerequisites and alarm consequences.

**Field technicians** combine medical assistance, repairs and recovery. A
standard medical item restores 20 health to an active operative, or returns a
downed operative at 10 health. A revived operative cannot act before its next
faction phase. Specialist training improves action efficiency rather than
granting limitless healing.

Every deployment should retain access to basic rescue and stabilization. No
mandatory character acts as the campaign’s medical key.

#### Remote control and machine recruitment

Temporary control of a hostile droid does not create a free army.

Each commanded action spends both the droid’s AP and the controlling
operative’s AP. An operative can maintain one such control link. The droid
cannot receive a second AP refresh through changing ownership.

A permanently allied autonomous droid occupies a normal deployment slot and
acts independently. Gaining emergency access to a machine is not equivalent to
earning its cooperation.

Small service droids can use interior routes. Large loaders occupy broader
footprints and cannot pass through ordinary flat doorways. Their strength
includes moving cover and cargo; their size is a genuine limitation.

#### Casualties

At zero core health, an operative becomes downed. A three-round recovery window
begins, excluding the round in which they fell. Stabilization stops that
countdown.

The player can carry casualties to extraction. Unrecovered operatives may die
or enter a capture branch, according to the mission’s declared circumstances.

No single protagonist’s incapacitation automatically ends every operation.
Failure concerns what the squad can still accomplish and whom it can recover.

### 9. Factions and enemy behaviour

The playable example implements a subset of these rules. See the
[defender decision record](adrs/adr-0002-defender-decisions.md).

**Ghost Nyan** is the player’s small field cell. Its advantage is flexibility,
local relationships and the willingness to use infrastructure in ways its
owners did not intend.

**Helios** controls security services, building systems and parts of the
housing economy. Its corporate militia uses coordinated fields of fire,
cameras, shields and limited support vehicles. Individual units have
professional but bounded information.

**The Tenement Councils** represent distinct resident organizations, not one
universal approval meter. One block might supply roof access while another
refuses entry after damage to shared utilities.

**The Free Loaders** are a loose association of autonomous industrial machines
and their collaborators. Some want freedom of movement; others want continuity
of work, protection of their workshops or independence from both corporations
and human factions.

**The Grey Exchange** supplies equipment, information and jobs through
competing traders. It can introduce obligations and compromised hardware
without becoming a random punishment generator.

Enemy composition should create different problems rather than merely different
health totals.

A rifle patrol provides observation and fire. A shield unit protects an
approach. A sensor operator makes concealment unreliable. A support carrier
restores limited ammunition or component function. A loader changes the map. A
corporate systems specialist contests access to building controls.

Disabling the support carrier may matter more than attacking the largest
machine.

Enemies use the same AP, heat, ammunition and visibility rules as the player.
They can retreat, change weapons, vent or attempt repairs, but only with the
resources they actually possess.

Elite opponents improve coordination and combine capabilities. Bosses should
not rely on unexplained immunity to every interesting mechanic.

### 10. Campaign, progression and mission outcomes

The campaign uses linked neighbourhood operations rather than an unrestricted
city-conquest simulation.

Between missions, the player visits a safehouse, clinic, workshop and local
contacts. They repair equipment, select training, examine intelligence and
choose an approach to the next operation.

Credits purchase equipment and consumables. Salvaged hardware exists as actual
items. Intelligence changes what the player knows and which opportunities they
can access; it need not become another fungible currency.

Relationships and infrastructure states persist separately. Maintaining a
pumping station can preserve a route and keep a block inhabited. Saving a
technician can add workshop capabilities. Taking corporate equipment can alter
the opposition’s subsequent deployment.

Consequences must follow information the player could reasonably possess. Do
not punish an apparently harmless switch interaction with an unannounced
catastrophe in another district.

#### Progression without farming

Operations award a fixed training budget based on objectives and recoveries,
not individual killing blows.

Reconnaissance, extraction, disabling machinery and avoiding unnecessary combat
can all achieve full progression rewards. Repeatedly repairing and destroying
the same component yields nothing additional.

Reserve characters receive enough shared development to remain deployable,
while field experience and chosen training produce specialization. New recruits
arrive at campaign-appropriate competence.

This deliberately rejects the kill-feeding and repeated component-destruction
incentives described in the supplied Wachenröder and Front Mission guides. [W,
F]

Growth primarily unlocks techniques, equipment compatibility and alternative
actions. It should not make an early-game firearm numerically irrelevant.

#### Mission grammar

Operations combine an objective, an opposition plan, a spatial constraint and
an extraction condition.

Rescue requires reaching people and getting them out. Theft requires recovering
a transferable object, not keeping its first carrier alive at all costs.
Sabotage specifies the systems that must cease functioning. Defence concerns
something with a purpose: an evacuation, a repair operation or a transmission.

A holdout ends when the protected process completes, not when an arbitrary
infinite army has supplied enough corpses.

Every briefing separates primary objectives, optional objectives, deadlines and
extraction requirements. Completing a primary objective does not silently
abandon the squad.

Once extraction becomes possible, the player chooses whether to finish the
operation or continue pursuing additional goals. Leaving people behind requires
explicit confirmation.

Failure can preserve partial success. Retrieved evidence remains retrieved;
rescued people remain rescued. Emergency support restores a viable baseline
loadout so that one bad mission does not force a prolonged grind or an
economically unwinnable campaign.

### 11. Reference operation: “No Hot Water”

A Helios security team occupies a tenement while a corporate systems crew
removes its resident registry. Two residents remain detained upstairs. A loader
blocks the courtyard, and damaged basement equipment is flooding a service
route.

The map contains a basement, ground floor, two upper floors and a roof. Three
entry choices lead through the street frontage, an adjacent roof connection or
the basement service route.

The player deploys four operatives. Initial opposition consists of four militia
rifle units, one shield unit, one systems specialist and a courtyard loader.
Cameras cover selected approaches.

**Primary objectives:** recover the registry cartridge, extract both detained
residents, and extract at least one operative by the end of round ten.

**Full-success conditions:** recover every deployed operative.

**Optional outcomes:** preserve the pumping equipment and recover an intact
loader control module.

The operation offers three materially different approaches.

A quiet team isolates a camera circuit, uses upper-floor routes and extracts
before security can organize. It spends AP and specialist capacity on access
rather than damage.

An assault team opens a faster route and disables the loader’s weapon or
locomotion system. This exposes the squad to more observation and consumes
heat, but can shorten the extraction path.

An infrastructure-led team reroutes power to a service lift while limiting
corporate network access. It gains mobility, but must account for which other
systems lose power.

The registry remains a physical object. If its carrier falls, someone else can
recover it.

#### An example action sequence

A recon operative begins with **100 AP and 40 heat**.

They walk three orthogonal tiles for 12 AP, rotate 90 degrees for 2 AP, and
take an aimed standard-output shot at an exposed militia weapon component for
40 AP.

The component has 24 integrity and 6 armour. The carbine has 32 attack power
and 4 penetration:

**Damage on a hit = 32 − (6 − 4) = 30.**

The shot disables the component if it connects. With 70 Marksmanship, the aimed
bonus and component penalty cancel, giving a 70% hit chance before any other
modifiers.

The operative has spent 54 AP and generated 18 heat.

They reserve 30 AP and assign the remaining 16 to rest, removing 4 heat. They
therefore end the phase at **54 heat**, with a reaction available.

If they subsequently fire a standard snapshot during that reaction, heat rises
to **72**. Their rig becomes easier for thermal sensors to detect. At the
beginning of their next phase, ordinary passive cooling reduces it to **57**.

The decision was not simply “take the strongest shot”. The operative spent
additional actions to remove a weapon, retained a response, and accepted a
possible thermal exposure during the enemy phase.

If the precision attack misses, the remaining squad must solve that failure.
The example is a conditional plan, not a guaranteed combo.

### 12. Interface and production boundaries

The interface must distinguish uncertainty in the world from uncertainty about
the rules.

A movement preview shows its cost, remaining AP, affordable attacks, reaction
reserve, traversed hazards and intended final facing. An attack preview shows
trajectory, probability, affected component, damage on a hit, ammunition, heat
and possible thermal lock.

Observed enemy information includes available equipment, component state,
facing and known heat state. Unknown or stale information carries a visible
qualification.

Multi-floor maps need floor isolation, cutaway walls, vertical route markers
and an overview that preserves relationships between levels. Camera movement
must never reveal hidden units.

Movement pauses on new contact, newly discovered hazards or invalidated routes.
Inspection, camera rotation, map scrolling and reading a character sheet cost
nothing.

Grenade preparation and throwing form a single confirmed command unless the
player explicitly chooses to place a timed device. Interface selection never
detonates equipment.

Undo applies only to actions that revealed no new information and resolved no
uncertain outcome. The combat log explains what happened without exposing
observations the faction never received.

Optional close-up attack animations must remain skippable, including boss
techniques.

The expanded prototype uses
[one section for placement and collision](adrs/adr-0003-district-sections.md).
This keeps a stair, a gantry or a solid terrace in register with the tactical
board across changes of floor. A [shared side](adrs/adr-0007-shared-sides.md)
separates neighbouring cells across a wall. In the expanded prototype a
straight step through a closed door costs 4 AP extra. The leaf closes behind
the traveller before the next observation. An adjacent operative can instead
issue an [explicit door order](adrs/adr-0009-explicit-door-orders.md) for 4 AP.
Opening a door that way exposes the sight line in both directions. The door
stays open across moves and phase changes until a close order. Inspecting
another storey and previewing a local order are free. Each confirmed stair or
ladder crossing costs 20 AP.

The
[expanded trial design](adrs/adr-0004-paired-trials-and-bounded-histories.md)
uses this same board to compare patrols. Record survival and pace separately
from extraction. A victory with four surviving operatives still leaves open the
question of whether all four could have reached the exit. The
[paired experiments](self-play.md) keep candidate rules outside ordinary play.

The [local campaign](adrs/adr-0005-local-campaign-progress.md) links all 29
expanded operations in order. The player can replay a win without losing later
clearances. The current prototype tracks those wins and accessibility settings
between launches. The roster, resources and neighbourhood consequences in
section 10 remain part of the wider design.

The [field cast](adrs/adr-0011-field-cast.md) uses a stable number for each
named person or machine. A mission can list known participants before
deployment. Inspecting their dossiers leaves the tactical observations and
progress unchanged. Field size comes from each design's ground support. The
[field animation player](adrs/adr-0012-field-motion.md) uses the same drawings
for a guide demonstration and an observed action. In battle, the observer's
recorded view determines which bodies, gestures and tracers appear.

The [default evaluator](adrs/adr-0010-evaluator-selection.md) uses in-memory
DBSP for defender eligibility and weapon damage on Windows and Unix. For
example, disabling the rifle on one guard must leave a second guard's firing
options intact. Only the first guard loses access to that weapon.

#### First playable slice

Build one tenement map, four operatives, a rifle militia unit, a shield unit
and one loader. Include two direct weapons, one contact weapon, smoke, medical
supplies, one hackable circuit and three meaningful components.

Prove the 100-AP economy, reserved reactions, thermal choices, multi-floor
sight lines, component disabling and extraction before expanding the campaign.

Do not begin with full structural collapse, unrestricted destructibility,
procedural city generation, a second campaign or a huge equipment catalogue.

The underlying simulation should own geometry, observations, resources and
objective state. Commands validate against that state and emit events. The
renderer and previews query the same rules rather than maintaining parallel
interpretations.

Initial automated checks should establish that AP cannot be spent twice,
reserves cannot also provide cooling, reactions cannot recurse, ownership
changes cannot refresh AP, hidden events cannot leak through the interface, and
deterministic replays produce identical outcomes.

Playtests should then challenge four specific design bets:

**Output choice:** do quiet, standard and surge fire each become preferable
under identifiable circumstances?

**Component choice:** does disabling equipment sometimes beat attacking the
core, without becoming universally correct?

**Reaction choice:** can a prepared defence hold space without making movement
irrational?

**Environmental choice:** does the building create useful alternatives without
requiring players to inspect every pipe?

A later skirmish mode can reuse the same rules for asymmetric
attacker-versus-defender scenarios. Test balance through paired matches with
exchanged roles, rather than assuming equal unit counts make an asymmetric
mission fair.

The target experience is a squad extracting two residents through a newly
opened service route while a disabled loader blocks pursuit, one operative
covers the landing, and another cannot risk another powered shot because their
cooling system has already reached its limit.

That situation should emerge from a small set of understandable rules.

### Reference notes

The design references the material supplied with the brief, rather than
independently verified implementations:

**[W]** D. Thompson, *Wachenröder FAQ*, particularly “About the Game”, “Playing
the Game”, equipment and battle-strategy sections.

**[F]** Angelo Pineda, *Front Mission 1st FAQ/Walkthrough*, particularly setup
advice, component-disabling examples, supply support and progression-farming
sections.

**[L]** Elliot Long / Ny0Cloud, *Laser Squad FAQ / Strategy Guide*,
particularly opportunity fire, equipment budgets, information inference and
asymmetric mission objectives.

**[S]** Krisalis, *Sabre Team English Instructions*, particularly action costs,
encumbrance, opportunity movement, observation and hostage extraction.
