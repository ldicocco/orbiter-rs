# Appendix A · From the Orbiter API to the ECS

This appendix is for people who know Orbiter's C++ interface and want to know where its functions
went. It goes through the headers in `Orbitersdk/include` at the commit named in `upstream.toml`,
group by group. Chapter 10 has the reasons, Volume 1, Appendix G does the same for the source files.

Every name in the right column exists, and `cargo doc --open` describes it. Two marks stand for what
does not:

- **not yet**: the program can do it for its own ships, or it should, but a plugin has no way to ask
  for it
- **not planned**: nothing takes the place of the function, or nobody needs it any more

## The idea

In C++ you write a class, `class MyShip: public VESSEL4`. The simulator calls its functions, and in
them you call functions of the simulator. In an ECS there is no such conversation. A ship is an *entity*,
its properties are *components*, and what it does is written in *systems*, which run at a chosen
place in the schedule.

| In C++ | In the port |
|---|---|
| a class derived from `VESSEL4` | a ship file; if this is not enough, a `Module` as well |
| a member variable | a component |
| `GetSomething()` | read a component |
| `SetSomething()` | write a component, or call a function that gets the whole `World` |
| `clbkSomething()` | a system at a place in the schedule |
| `OBJHANDLE`, `VESSEL*` | `Entity` |
| `THRUSTER_HANDLE`, `DOCKHANDLE`, … | `Entity`, one of the `Parts` of the ship |
| `oapi…()` with a state of the simulation | a resource |
| `dynamic_cast<DeltaGlider*>(v)` | a query for a component that only this class has |

In a sentence: what a ship *is* moves into data, and what it *does* no longer belongs to it alone.

A function of the original can do anything at any time. A system says in its parameters what it
reads and what it changes. For things that touch many entities at once, such as docking, there are
functions that take the whole world. They are written `dock` or `release` here, with a small letter,
and a system calls them if its only parameter is `&mut World`.

## Callbacks and the schedule

![One frame in the original and in the port. What a callback does before or after the step, a system does before the phase Forces or after the phase Publish.](../images/app-a-frame.svg)

### Of a ship

`VESSEL2`, and what `VESSEL3` and `VESSEL4` added:

| Callback | In the port |
|---|---|
| `clbkSetClassCaps` | the ship file, or `Module::design` |
| `clbkLoadStateEx`, `clbkSetStateEx`, `clbkPostCreation` | `Module::rig` |
| `clbkSaveState` | `Module::write` |
| `clbkPreStep` | a system in the set `Moment::Steer` |
| `AddForce` in one of the two | a system in the set `Moment::Push` |
| `clbkPostStep` | a system in the set `Moment::Watch` |
| `clbkGetRadiationForce` | the component `Sail`, and a system in `Moment::Push` that reads `Sunshine` |
| `clbkNavProcess` | a system in `Moment::Steer` |
| `clbkRCSMode`, `clbkADCtrlMode`, `clbkNavMode` | a query with `Changed<SmallThrusters>`, `Changed<Rudders>`, `Changed<Autopilot>` |
| `clbkHUDMode`, `clbkMFDMode` | the resources `HeadUp` and `Displays`, with `is_changed` |
| `clbkFocusChanged` | the resource `Focus`, with `is_changed` |
| `clbkDockEvent` | a query with `Added<DockedTo>` on the ports |
| `clbkPlaybackEvent` | not yet: a film repeats what belongs to the design (Chapter 8) |
| `clbkAnimate` | not needed: the picture follows `AnimationStates` |
| `clbkVisualCreated`, `clbkVisualDestroyed` | not needed: a ship does not know whether somebody looks at it |
| `clbkConsumeDirectKey`, `clbkConsumeBufferedKey` | a `[[device]]` with a number, which has a key of its own; everything else reads the resource `Keyboard` |
| `clbkLoadPanel2D`, `clbkLoadVC`, `clbkPanelMouseEvent`, `clbkVCMouseEvent`, `clbkPanelRedrawEvent`, `clbkVCRedrawEvent` | the components `Panels` and `VirtualCockpit` (Chapters 2 and 3); not yet for plugins |
| `clbkLoadGenericCockpit` | not needed: every ship has it |
| `clbkDrawHUD`, `clbkRenderHUD` | not yet |
| `clbkGeneric` | messages of your own |
| `clbkLoadPanel` | not planned: the older panels made of bitmaps |

### Of a module

| Callback of `oapi::Module` | In the port |
|---|---|
| `InitModule`, `ExitModule` | the function that adds the plugin to the `App` |
| `clbkSimulationStart`, `clbkSimulationEnd` | the schedules `BeginFlight` and `EndFlight` |
| `clbkPreStep`, `clbkPostStep` | as for a ship |
| `clbkTimeJump`, `clbkVesselJump` | not yet: a system sees the new date in `Clock` |
| `clbkTimeAccChanged` | `Clock`, function `warp` |
| `clbkPause` | not needed: during a pause `SimStep` does not run |
| `clbkFocusChanged` | the resource `Focus`, with `is_changed` |
| `clbkNewVessel`, `clbkDeleteVessel` | a query with `Added<Ship>`, and `RemovedComponents<Ship>` |
| `clbkProcessMouse`, `clbkProcessKeyboardImmediate`, `clbkProcessKeyboardBuffered` | Bevy's input, or the resource `Keyboard` for keys that are meant for the ship |

### Of a planet

| Callback of `CELBODY`, `CELBODY2`, `ATMOSPHERE` | In the port |
|---|---|
| `clbkInit` | the configuration file |
| `bEphemeris`, `clbkEphemeris`, `clbkFastEphemeris` | the trait `Ephemeris` with one function for any time; not yet for plugins |
| `clbkAtmParam`, `clbkConstants`, `clbkParams`, `clbkName` | the structure `Atmosphere` (Volume 3, Chapter 2); not yet for plugins |

### Of an instrument

| `MFD`, `MFD2`, `GraphMFD`, `ExternMFD` | In the port |
|---|---|
| `Update` | the trait `Instrument`, function `draw`, which returns a `Sketch` |
| `ButtonLabel`, `ButtonMenu` | `Instrument::buttons` |
| `ConsumeButton`, `ConsumeKeyBuffered`, `ConsumeKeyImmediate` | `Instrument::press`, and `choose` for lists |
| `ReadStatus`, `WriteStatus` | `Instrument::read` and `Instrument::write` |
| `StoreStatus`, `RecallStatus` | not needed: an instrument keeps its state when it is hidden |
| the diagrams of `GraphMFD` | the module `mfd::chart` of `orbiter-core` |
| `ExternMFD` with `clbkUpdate`, `clbkRefreshDisplay`, `clbkRefreshButtons`, `clbkFocusChanged`, `SetVessel` | not yet: the same instrument in a window |

## Methods of a ship

The classes `VESSEL` to `VESSEL4`, in the order of the header. Where the last column names a
component, reading it replaces the function that begins with `Get`, and writing it the one with
`Set`.

### Description

| Methods | In the port |
|---|---|
| `Version`, `GetHandle`, `GetEditorModule` | not needed |
| `GetName`, `GetClassName` | `Name`, `VesselClass` |
| `GetFlightModel` | not yet: a ship has it from its beginning |
| `GetDamageModel` | the resource `Failures` |
| `GetEnableFocus`, `SetEnableFocus` | the key `pilot` of the ship file; the component `Pilot`, without which a ship listens to nobody |
| `GetSize`, `SetSize`, `GetEmptyMass`, `SetEmptyMass` | `Hull`, fields `size` and `empty_mass` |
| `GetPMI`, `SetPMI`, `GetGravityGradientDamping`, `SetGravityGradientDamping` | `Rigid`, fields `inertia` and `damping` |
| `GetCrossSections`, `SetCrossSections` | `Wings` |
| `GetTouchdownPoint`, `SetTouchdownPoints`, `GetTouchdownPointCount`, `GetCOG_elev`, `SetSurfaceFrictionCoeff` | `Feet` |
| `GetClipRadius`, `SetClipRadius`, `SetVisibilityLimit`, `SetAlbedoRGB` | not planned: Bevy computes bounds, and the light of a distant ship comes from its material |

### State

| Methods | In the port |
|---|---|
| `GetStatus`, `GetStatusEx` | `State`, which is in the axes of the whole system; `Course`, relative to the body that a ship `Orbits` |
| `DefSetState`, `DefSetStateEx`, `SetGlobalOrientation`, `SetAngularVel` | the function `edit`, with one of the values of `Edit` |
| `GetFlightStatus`, `GroundContact` | `Landed`, which only a ship at rest has; `Footing` for one that rolls |
| `GetMass` | `Mass`, the sum over ship, tanks, crew and cargo |
| `GetGlobalPos`, `GetGlobalVel`, `GetRelativePos`, `GetRelativeVel` | `State`, and the difference of two of them |
| `GetAngularVel`, `GetGlobalOrientation`, `GetRotationMatrix`, `SetRotationMatrix` | `Attitude` |
| `GetAngularAcc`, `GetLinearMoment`, `GetAngularMoment` | `Push`: the force and the torque of a step |
| `OrbitStabilised`, `NonsphericalGravityEnabled` | the resource `Integration`; `Uneven` on a planet |
| `GetADCtrlMode`, `SetADCtrlMode` | `Rudders` |
| `ActivateNavmode`, `DeactivateNavmode`, `ToggleNavmode`, `GetNavmodeState`, `GetHoverHoldAltitude`, `SetHoverHoldAltitude` | `Autopilot` |

### Orbit, ground and air

| Methods | In the port |
|---|---|
| `GetGravityRef`, `GetSurfaceRef`, `GetAtmRef` | `Orbits` |
| `GetElements`, `SetElements`, `GetSMi`, `GetArgPer`, `GetPeDist`, `GetApDist` | `Orbit` of `orbiter-core`, computed from `Course` when asked (Volume 1, Chapter 7) |
| `GetAltitude`, `GetPitch`, `GetBank`, `GetYaw`, `GetEquPos`, `GetSurfaceElevation`, `GetSurfaceNormal`, `GetGroundspeed`, `GetGroundspeedVector` | `Nearby`: the fields `altitude`, `angles`, `place`, `ground` and `velocity` |
| `GetAtmTemperature`, `GetAtmDensity`, `GetAtmPressure` | `Nearby`, field `air` |
| `GetDynPressure`, `GetMachNumber`, `GetAirspeed`, `GetAirspeedVector`, `GetHorizonAirspeedVector`, `GetShipAirspeedVector`, `GetAOA`, `GetSlipAngle` | `Nearby`, field `stream` |

### Wings and forces

| Methods | In the port |
|---|---|
| `CreateAirfoil`, `CreateAirfoil2`, `CreateAirfoil3`, `CreateAirfoil4`, `GetAirfoilParam`, `EditAirfoil`, `DelAirfoil`, `ClearAirfoilDefinitions` | `[[air.wing]]` in the ship file; `Wings` |
| `CreateControlSurface`, `CreateControlSurface2`, `CreateControlSurface3`, `DelControlSurface`, `ClearControlSurfaceDefinitions` | `[[air.rudder]]`; `Wings` |
| `SetControlSurfaceLevel`, `GetControlSurfaceLevel` | `Rudders` |
| `CreateVariableDragElement`, `ClearVariableDragElements`, `GetRotDrag`, `SetRotDrag` | the block `[air]`; `Wings` |
| `GetCW`, `SetCW`, `GetWingAspect`, `SetWingAspect`, `GetWingEffectiveness`, `SetWingEffectiveness`, `GetPitchMomentScale`, `SetPitchMomentScale`, `GetYawMomentScale`, `SetYawMomentScale`, `GetTrimScale`, `SetTrimScale`, `SetLiftCoeffFunc` | the older model: from a `.cfg` file into `Wings` |
| `GetLift`, `GetDrag`, `GetSideForce`, `GetWeightVector`, `GetThrustVector`, `GetLiftVector`, `GetDragVector`, `GetSideForceVector`, `GetForceVector`, `GetTorqueVector` | `Forces::on` |
| `AddForce` | a system in the set `Moment::Push` that adds to `Push` |
| `GetCollisionDebugData`, `GetCollisionPointCloud`, `GetCollisionHullIndices`, `IsConvexCollider`, `GetCollisionClearZones`, `GetCollisionClearZoneHullIndices`, `GetCollisionClearZoneHullIndicesByState`, `GetCollisionClearZonesByState`, `GetDockingCollisionDebug`, `GetDockClearCylinderParams` | `Shell` (Volume 3, Chapter 11) |

### Tanks and engines

| Methods | In the port |
|---|---|
| `CreatePropellantResource`, `DelPropellantResource`, `ClearPropellantResources`, `GetPropellantCount`, `GetPropellantHandleByIndex` | `[[tank]]` in the ship file; parts with `Tank` |
| `GetPropellantMaxMass`, `SetPropellantMaxMass`, `GetPropellantMass`, `SetPropellantMass`, `GetPropellantEfficiency`, `SetPropellantEfficiency` | the fields of `Tank` |
| `GetTotalPropellantMass` | a sum over the tanks |
| `GetPropellantFlowrate`, `GetTotalPropellantFlowrate`, `GetFuelRate` | `Engine::flow` for the level of each engine |
| `SetDefaultPropellantResource`, `GetDefaultPropellantResource`, `GetMaxFuelMass`, `SetMaxFuelMass`, `GetFuelMass`, `SetFuelMass` | not planned: name the tank |
| `CreateThruster`, `DelThruster`, `ClearThrusterDefinitions`, `GetThrusterCount`, `GetThrusterHandleByIndex` | `[[engine]]` in the ship file; parts with `Thruster`. The function `parts_with` lists them |
| `GetThrusterResource`, `SetThrusterResource` | the component `FedBy(tank)` |
| `GetThrusterRef`, `SetThrusterRef`, `GetThrusterDir`, `SetThrusterDir`, `GetThrusterMax0`, `SetThrusterMax0`, `GetThrusterMax`, `GetThrusterIsp0`, `GetThrusterIsp`, `SetThrusterIsp`, `GetThrusterMoment`, `GetISP`, `SetISP` | fields and functions of the `Engine` in `Thruster` |
| `GetThrusterLevel` | `Throttle::level` |
| `SetThrusterLevel`, `IncThrusterLevel` | `Throttle::lever` |
| `SetThrusterLevel_SingleStep`, `IncThrusterLevel_SingleStep`, `IncThrusterGroupLevel_SingleStep` | `Throttle::held`, which counts for one step; for a group, `Helm::hold` |
| `CreateThrusterGroup`, `DelThrusterGroup`, `GetThrusterGroupHandle`, `GetUserThrusterGroupHandleByIndex`, `GetUserThrusterGroupCount`, `GetGroupThrusterCount`, `GetGroupThruster`, `ThrusterGroupDefined` | `groups` of an engine in the ship file; parts with `ThrusterGroup` |
| `SetThrusterGroupLevel`, `IncThrusterGroupLevel`, `GetThrusterGroupLevel`, `GetManualControlLevel` | `Helm`, a parameter for systems; `put_lever`, for those who have the world |
| `GetAttitudeMode`, `SetAttitudeMode`, `ToggleAttitudeMode` | `SmallThrusters` |
| `GetAttitudeRotLevel`, `SetAttitudeRotLevel`, `GetAttitudeLinLevel`, `SetAttitudeLinLevel` | `Pilot::stick` and `Pilot::hold` |
| `SetMaxWheelbrakeForce`, `SetWheelbrakeLevel`, `GetWheelbrakeLevel` | `Brakes` |
| `SetNosewheelSteering`, `GetNosewheelSteering` | not planned: the original has switched it off |

### Docking and attachments

| Methods | In the port |
|---|---|
| `CreateDock`, `DelDock`, `ClearDockDefinitions`, `SetDockParams`, `GetDockParams`, `MoveDock`, `DockCount`, `GetDockHandle`, `GetDockIndex`, `SetDockMode` | `[[port]]` in the ship file; parts with `DockingPort` |
| `GetDockStatus`, `DockingStatus` | `DockedTo`, which both ports have |
| `Dock`, `Undock` | the functions `dock` and `undock` |
| `GetProxyDock`, `GetTargetDockAlignment` | `Cockpit`, with `nearest_port` and `approach` |
| `GetSupervessel`, `GetSupervesselCG`, `GetSuperstructureCG` | the functions `lead_of` and `company_of` (Volume 2, Chapter 15) |
| `CreateAttachment`, `DelAttachment`, `ClearAttachments`, `SetAttachmentParams`, `GetAttachmentParams`, `GetAttachmentId`, `AttachmentCount`, `GetAttachmentIndex`, `GetAttachmentHandle` | `[[hold]]` in the ship file; parts with `Attachment` |
| `GetAttachmentStatus`, `AttachChild`, `DetachChild` | the component `AttachedTo`, the functions `attach` and `release` |
| `ShiftCentreOfMass`, `ShiftCG` | not yet |

### Radio, lamps and flames

| Methods | In the port |
|---|---|
| `InitNavRadios`, `GetNavCount`, `SetNavChannel`, `GetNavChannel`, `GetNavRecvFreq` | the key `receivers` of the ship file; `Receivers` |
| `GetNavSource` | `Cockpit::signal` |
| `EnableTransponder`, `SetTransponderChannel`, `GetTransponder`, `EnableIDS`, `SetIDSChannel`, `GetIDS` | the key `transponder`, `Transponder`; for a port, `Beacon` |
| `AddBeacon`, `DelBeacon`, `ClearBeacons`, `GetBeacon` | `[[beacon]]` in the ship file; `Lamps` |
| `AddPointLight`, `AddSpotLight`, `LightEmitterCount`, `GetLightEmitter`, `DelLightEmitter`, `ClearLightEmitters` | not yet for plugins |
| `AddExhaust`, `DelExhaust`, `GetExhaustCount`, `GetExhaustSpec`, `GetExhaustLevel` | `flames` of an engine; `Fire` |
| `AddParticleStream`, `AddExhaustStream`, `DelExhaustStream` | `puffs` of an engine; `Fire` |
| `AddReentryStream`, `SetReentryTexture` | not needed: every ship glows (Volume 3, Chapter 16) |

### Models and animations

| Methods | In the port |
|---|---|
| `AddMesh`, `InsertMesh`, `DelMesh`, `ClearMeshes`, `ShiftMesh`, `ShiftMeshes`, `GetMeshOffset`, `GetMeshCount`, `GetMesh`, `GetMeshName` | `[[mesh]]` in the ship file; `Shape`, which names the meshes and their places |
| `GetMeshVisibilityMode`, `SetMeshVisibilityMode` | not yet; `Hidden` hides groups of a mesh |
| `GetDevMesh`, `GetMeshTemplate`, `CopyMeshFromTemplate`, `MeshModified`, `MeshgroupTransform` | not planned: a mesh is an asset, and its parts are entities |
| `CreateAnimation`, `DelAnimation`, `AddAnimationComponent`, `DelAnimationComponent` | `[[device]]` with its `[[device.moves]]`; `Shape`, field `animations` |
| `SetAnimation`, `GetAnimation`, `GetAnimPtr` | `AnimationStates` |
| `RegisterAnimation`, `UnregisterAnimation` | not needed |
| the class `AnimState` | `Progress`, with a number between 0 and 1 |

### The pilot and the cockpit

| Methods | In the port |
|---|---|
| `SetCameraOffset`, `GetCameraOffset` | the key `eyes` of the ship file; `Hull`, field `seat` |
| `SetCameraDefaultDirection`, `GetCameraDefaultDirection`, `SetCameraCatchAngle`, `SetCameraRotationRange`, `SetCameraShiftRange`, `SetCameraMovement` | the seats of a `VirtualCockpit`; not yet for plugins |
| `TriggerPanelRedrawArea`, `TriggerRedrawArea` | not needed: what has changed is drawn again |
| `SetPanelBackground`, `SetPanelScaling`, `RegisterPanelMFDGeometry`, `RegisterPanelArea` | `Panels`; not yet for plugins |
| `RegisterMFDMode`, `UnregisterMFDMode` | `Displays::offer`, with `Instrument::is_for` as the condition |

### Coordinates, recording, files

| Methods | In the port |
|---|---|
| `GlobalRot`, `Local2Global`, `Global2Local`, `Local2Rel` | the quaternion in `Attitude`, and the place in `State` |
| `HorizonRot`, `HorizonInvRot` | `Nearby`, field `angles` |
| `Recording`, `Playback` | the resources `Recorder` and `Playing` |
| `RecordEvent` | not needed for what belongs to the design; not yet for the rest |
| `ParseScenarioLineEx` | `Module::rig` gets all lines as `Notes` |
| `SendBufferedKey` | not planned: call the function behind the key, such as `operate` |

The methods in the group "Obsolete methods" of the header, 30 names such as `SetEngineLevel` and
`AddExhaustRef`, are not planned.

## Functions of the simulator

The functions whose names begin with `oapi`, by the groups of `OrbiterAPI.h`. The prefix is left out
in the table: `GetSimTime` stands for `oapiGetSimTime`.

### Objects

| Functions | In the port |
|---|---|
| `GetObjectByName`, `GetVesselByName`, `GetGbodyByName`, `GetBaseByName` | a query for `Name` |
| `GetObjectByIndex`, `GetVesselByIndex`, `GetGbodyByIndex`, `GetBaseByIndex`, `GetObjectCount`, `GetVesselCount`, `GetGbodyCount`, `GetBaseCount` | iterate over a query |
| `GetObjectType`, `GetObjectParam`, `IsVessel`, `GetObjectName`, `GetObjectFileName` | the components of the entity: `Ship`, `Celestial`, `SurfaceBase` |
| `GetGbodyParent`, `GetGbodyChild` | the relation `Orbits`, and `Satellites` for the way back |
| `GetFocusObject`, `SetFocusObject`, `GetFocusInterface`, `GetVesselInterface`, `GetCelbodyInterface` | the resource `Focus` |
| `CreateVessel`, `CreateVesselEx`, `DeleteVessel` | the functions `create` and `remove` of the module `editing` |
| `GetDisabledCollisionPairCount`, `GetDisabledCollisionPair` | not planned |
| `GetBarycentre` | not needed: the center of the system is the origin of all places |

### Reading bodies and ships

| Functions | In the port |
|---|---|
| `GetSize`, `GetMass`, `GetGlobalPos`, `GetGlobalVel`, `GetRelativePos`, `GetRelativeVel` | `Radius`, `Mass`, `State` |
| `GetEmptyMass`, `SetEmptyMass`, `GetFuelMass`, `GetMaxFuelMass`, `GetPropellantHandle`, `GetPropellantMass`, `GetPropellantMaxMass` | `Hull`, `Tank` |
| `GetDockHandle`, `GetDockStatus`, `GetDockOwner` | `DockingPort`, `DockedTo`, `PartOf` |
| `SetAutoCapture` | the resource `DockingRules` |
| `GetAltitude`, `GetPitch`, `GetBank`, `GetHeading`, `GetEquPos`, `GetGroundspeed`, `GetGroundspeedVector`, `GetAirspeed`, `GetAirspeedVector`, `GetAtm` | `Nearby` |
| `GetInducedDrag`, `GetWaveDrag` | functions of `orbiter-core`, in the module `aerodynamics` |
| `GetEngineStatus`, `SetEngineLevel`, `GetAttitudeMode`, `SetAttitudeMode`, `ToggleAttitudeMode` | `Throttle`, `SmallThrusters` |
| all of these with `Focus` in their name, such as `GetFocusAltitude` | the same components of the ship in `Focus` |

### Planets, bases and radio

| Functions | In the port |
|---|---|
| `GetPlanetPeriod`, `GetPlanetObliquity`, `GetPlanetTheta`, `GetPlanetObliquityMatrix`, `GetPlanetCurrentRotation` | `Rotation` (Volume 1, Chapter 13) |
| `PlanetHasAtmosphere`, `GetPlanetAtmParams`, `GetPlanetAtmConstants` | `Envelope` |
| `GetWindVector` | not yet: there is no wind |
| `GetGroundVector` | a function of the `Spin` in `Rotation` |
| `GetPlanetJCoeffCount`, `GetPlanetJCoeff` | `Uneven` |
| `ElevationManager`, `SurfaceElevation`, `SurfaceElevationEx` | `Terrain` (Volume 3, Chapter 8) |
| `GetBasePlanet`, `GetBaseEquPos`, `GetBasePadCount`, `GetBasePadEquPos`, `GetBasePadStatus`, `GetBasePadNav` | `SurfaceBase` |
| `GetNavPos`, `GetNavChannel`, `GetNavFreq`, `GetNavSignal`, `GetNavRange`, `GetNavType`, `GetNavData`, `GetNavDescr`, `NavInRange` | `Stations`; `Cockpit::signal` |

### Time

| Functions | In the port |
|---|---|
| `GetSimTime`, `GetSimStep`, `GetSimMJD`, `Time2MJD`, `GetTimeAcceleration` | the resource `Clock`, with `now`, `step`, `date` and `warp` |
| `SetSimMJD` | the functions `jump` and `jump_to` |
| `SetTimeAcceleration` | `set_warp` of `Clock` |
| `SetPause`, `GetPause` | not yet for plugins |
| `GetSysTime`, `GetSysStep`, `GetSysMJD`, `GetFrameRate` | Bevy's `Time<Real>` and its frame statistics |

### Camera

| Functions | In the port |
|---|---|
| `CameraInternal`, `CameraMode`, `CockpitMode`, `CameraTarget`, `VCPosition`, `CameraProxyGbody`, `CameraAperture` | the resource `Observer`, whose field `tie` says to what the camera is tied; `Deck`, for the kind of cockpit |
| `CameraGlobalPos`, `CameraGlobalDir`, `CameraRotationMatrix`, `CameraTargetDist`, `CameraAzimuth`, `CameraPolar` | the resource `CurrentView` |
| `CameraSetAperture`, `CameraScaleDist`, `CameraRotAzimuth`, `CameraRotPolar`, `CameraSetCockpitDir`, `CameraAttach`, `SetCameraMode`, `MoveGroundCamera` | the fields and functions of `Observer` |
| `ExternalCameraControl::clbkPoll` | not yet: head trackers |

### Instruments and panels

| Functions | In the port |
|---|---|
| `SetHUDMode`, `GetHUDMode`, `ToggleHUDColour`, `RenderHUD` | the resource `HeadUp` |
| `GetHUDIntensity`, `SetHUDIntensity`, `IncHUDIntensity`, `DecHUDIntensity` | not yet |
| `OpenMFD`, `GetMFDMode`, `RefreshMFDButtons`, `MFDButtonLabel` | the resource `Displays`, with one `Mfd` for each `Side` |
| `ToggleMFD_on`, `SendMFDKey`, `ProcessMFDButton` | the functions `press`, `press_below` and `press_page` |
| `SetMFDRefreshIntervalMultiplier` | `Instrument::interval`, and a setting of the pilot |
| `RegisterMFDMode`, `UnregisterMFDMode`, `DisableMFDMode`, `GetMFDModeSpecEx` | `Displays::offer` |
| `BroadcastMFDMessage` | not planned |
| `RegisterMFD`, `RegisterExternMFD`, `UnregisterExternMFD`, `RegisterPanelBackground`, `RegisterPanelArea`, `SetPanelNeighbours`, `SetDefNavDisplay`, `SetDefRCSDisplay`, `GetPanelScale`, `GetPanel2DScale`, `SetPanelBlink`, `BltPanelAreaBackground` | `Panels`; not yet for plugins |
| `SwitchPanel`, `SetPanel` | the resource `Deck` |
| `VCRegisterMFD`, `VCRegisterArea`, `VCSetAreaClickmode_Spherical`, `VCSetAreaClickmode_Quadrilateral`, `VCSetNeighbours`, `VCTriggerRedrawArea`, `VCRegisterHUD` | `VirtualCockpit`; not yet for plugins |

### Meshes, pictures and drawing

| Functions | In the port |
|---|---|
| `LoadMesh`, `LoadMeshGlobal`, `GetMeshFilename`, `CreateMesh`, `DeleteMesh` | `Model` of `orbiter-core`, which reads and writes `.msh` files |
| `GetMeshFlags`, `MeshGroupCount`, `MeshGroup`, `MeshGroupEx`, `AddMeshGroup`, `AddMeshGroupBlock`, `GetMeshGroup`, `EditMeshGroup` | `MeshGroup`; on the screen, Bevy's `Assets<Mesh>` |
| `MeshTextureCount`, `GetTextureHandle`, `LoadTexture`, `ReleaseTexture`, `SetTexture` | Bevy's `Assets<Image>` |
| `MeshMaterialCount`, `MeshMaterial`, `MeshMaterialEx`, `AddMaterial`, `DeleteMaterial`, `SetMaterial`, `SetMaterialEx`, `SetMeshProperty` | Bevy's `Assets<StandardMaterial>` |
| `RegisterExhaustTexture`, `RegisterReentryTexture`, `RegisterParticleTexture`, `ParticleSetLevelRef` | not planned: flames and smoke are computed |
| `ObjectVisualPtr`, `SetShowGrapplePoints`, `GetShowGrapplePoints` | not needed |
| `GetSketchpad`, `ReleaseSketchpad`, `CreateFont`, `CreateFontEx`, `ReleaseFont`, `CreatePen`, `ReleasePen`, `CreateBrush`, `ReleaseBrush`, the class `oapi::Sketchpad` | `Sketch`, a list of lines and texts, and `Canvas`, which paints it (Volume 2, Chapter 10) |
| `CreateSurface`, `CreateSurfaceEx`, `LoadSurfaceEx`, `SaveSurface`, `CreateTextureSurface`, `GetSurfaceSize`, `GetImTextureID`, `DestroySurface`, `ClearSurface`, `SetSurfaceColourKey`, `ClearSurfaceColourKey`, `Blt`, `BeginBltGroup`, `EndBltGroup`, `ColourFill` | not planned: images are assets, and instruments draw on a canvas |
| `GetDC`, `ReleaseDC` | not planned: Windows only |
| the class `oapi::GraphicsClient` | not planned: Bevy is the renderer |

### Transformations

| Functions | In the port |
|---|---|
| `GetRotationMatrix`, `GlobalToLocal`, `LocalToGlobal` | the quaternion in `Attitude` or `Rotation`, and the place in `State` |
| `EquToLocal`, `LocalToEqu`, `EquToGlobal`, `GlobalToEqu`, `Orthodome` | functions of `orbiter-core`, in the module `frames` |

### Dialogs, keys and text

| Functions | In the port |
|---|---|
| `RegisterCustomCmd`, `UnregisterCustomCmd`, `RegisterCustomMenuCmd`, `UnregisterCustomMenuCmd`, `OpenDialog`, `OpenDialogEx`, `FindDialog`, `CloseDialog`, `GetDialogContext`, `RegisterWindow`, `AddTitleButton`, `GetTitleButtonState`, `SetTitleButtonState`, `DefDialogProc` | `add_window`: a title, and a function that draws with `egui` |
| `RegisterLaunchpadItem`, `UnregisterLaunchpadItem`, `FindLaunchpadItem` | not yet: pages of the Launchpad |
| `AddNotification`, `OpenHelp`, `OpenLaunchpadHelp` | not yet |
| `GetMainMenuVisibilityMode`, `SetMainMenuVisibilityMode`, `GetMainInfoVisibilityMode`, `SetMainInfoVisibilityMode` | not planned |
| `OpenInputBox`, `OpenInputBoxEx` | a line of text in a window with `egui` |
| `SimulateBufferedKey`, `SimulateImmediateKey`, `AcceptDelayedKey` | not planned: call the function behind the key |
| `GetKeyState` | the resource `Keyboard` |
| `CreateAnnotation`, `DelAnnotation`, `AnnotationSetPos`, `AnnotationSetSize`, `AnnotationSetColour`, `AnnotationSetText` | the resource `Caption` in a film; not yet for the rest |

### Files, scripts and the rest

| Functions | In the port |
|---|---|
| `OpenFile`, `CloseFile`, `WriteLine`, the functions `ReadItem_…`, `WriteItem_…`, `ReadScenario_nextline`, `WriteScenario_…` | `Config` for files, `Notes` for the lines of a ship in a scenario; `Installation`, which also looks into add-ons |
| `SaveScenario` | the function `save` of the module `loading` |
| `WriteLog`, `WriteLogV`, `WriteLogError`, `DebugString` | the macros `info!`, `warn!` and `debug!` |
| `CreateInterpreter`, `DelInterpreter`, `ExecScriptCmd`, `AsyncScriptCmd`, `GetLua` | scripts (Chapter 11) |
| `Rand`, `GetColour` | `Dice`, which begins with a number that you choose; Bevy's `Color` |
| `Deflate`, `Inflate` | not planned |
| `GetOrbiterVersion`, `GetCmdLine`, `GetViewportSize` | not needed; `Simulator` reads the options; Bevy's window |
| `GetModuleVersion`, `GetOrbiterInstance`, `RegisterModule` | not needed |
| the class `XRSound`, which belongs to the sounds of the original | the message `Noise`, for a sound that the program knows; not yet for files of your own |

The remaining functions of the group "Obsolete" are not planned.

## The same ship twice

Here is a ship with one engine that counts for how long the engine has worked. A line in the
scenario keeps the number. In C++:

```cpp
class Tug: public VESSEL4 {
    THRUSTER_HANDLE engine;
    double meter = 0.0;
public:
    Tug(OBJHANDLE h, int fm): VESSEL4(h, fm) {}
    void clbkSetClassCaps(FILEHANDLE cfg) override {
        SetSize(4.0);
        SetEmptyMass(2000.0);
        AddMesh("tug");
        PROPELLANT_HANDLE tank = CreatePropellantResource(1500.0);
        engine = CreateThruster(_V(0, 0, -3), _V(0, 0, 1), 2e4, tank, 3000.0);
        CreateThrusterGroup(&engine, 1, THGROUP_MAIN);
    }
    void clbkLoadStateEx(FILEHANDLE scn, void *status) override {
        char *line;
        while (oapiReadScenario_nextline(scn, line))
            if (!_strnicmp(line, "METER", 5)) sscanf(line + 5, "%lf", &meter);
            else ParseScenarioLineEx(line, status);
    }
    void clbkSaveState(FILEHANDLE scn) override {
        VESSEL4::clbkSaveState(scn);
        oapiWriteScenario_float(scn, "METER", meter);
    }
    void clbkPostStep(double simt, double simdt, double mjd) override {
        if (GetThrusterLevel(engine) > 0.0) meter += simdt;
    }
};

DLLCLBK VESSEL *ovcInit(OBJHANDLE h, int fm) { return new Tug(h, fm); }
DLLCLBK void ovcExit(VESSEL *ship) { delete static_cast<Tug*>(ship); }
```

Here, everything that the ship *is* goes into the file `Config/Vessels/Tug.toml`:

```toml
size = 4
mass = 2000
module = "Tug"

[[mesh]]
name = "tug"

[[tank]]
capacity = 1500

[[engine]]
groups = ["main"]
at = [0, 0, -3]
push = [0, 0, 1]
thrust = 20000
exhaust-speed = 3000
```

What it *does* goes into a plugin:

```rust
/// For how many seconds the engine has worked.
#[derive(Component)]
struct Meter(f64);

fn tug(app: &mut App) {
    app.add_ship(Module {
        // Instead of clbkLoadStateEx.
        rig: |ship, notes| {
            let seconds = notes.read("METER", |line| line.number())?;
            ship.insert(Meter(seconds.unwrap_or(0.0)));
            Ok(())
        },
        // Instead of clbkSaveState.
        write: |world, ship, notes| {
            if let Some(Meter(seconds)) = world.get(ship) {
                notes.set("METER", seconds);
            }
        },
        ..Module::new("Tug")
    })
    .add_systems(SimStep, count.in_set(Moment::Watch));
}

/// Instead of clbkPostStep, and for all ships of this class at once.
fn count(
    clock: Res<Clock>,
    mut tugs: Query<(&mut Meter, &Parts)>,
    engines: Query<&Throttle>,
) {
    for (mut meter, parts) in &mut tugs {
        let mut engines = parts.iter().filter_map(|part| engines.get(part).ok());
        if engines.any(|engine| engine.level > 0.0) {
            meter.0 += clock.step();
        }
    }
}
```

`volume-4/code/examples/appa_tug.rs` begins with a scenario that says `METER 100`, puts the lever
forward for a minute and back for another one, and saves:

```text
after a minute with the lever at 1: 160 s
after a minute with the lever at 0: 160 s

in the scenario:
  METER 160
```

The Rust side is not much shorter. It is divided differently. The ship file can be changed without a
compiler. The system does not ask which ship it is, because it finds all that have a `Meter`. And a
test can fly the ship without a window, as this example does. Chapter 10 has a larger ship of the
same kind, the Cricket, in the folder `templates`.
