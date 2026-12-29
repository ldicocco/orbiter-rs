# Appendix A · From the Orbiter API to the ECS

This appendix is for people who know Orbiter's C++ interface and want to know where its functions
went. It goes through the headers in `Orbitersdk/include` at the commit named in
`upstream.toml`, group by group. Chapter 10 has the reasons, Volume 1, Appendix G does the same for
the source files.

> [!NOTE]
> **Partly a plan.** What a ship needs in space exists since Volume 2: its state, tanks, engines,
> ports, attachments, radios, autopilots, the head-up display and the instruments. The names in
> these rows are those of the crate `orbiter-sim`. Air, ground, cockpits, commands, events and
> plugins are still missing. Their rows show the shape that is planned, and the names may be
> different in the end. "Not planned" means that nothing takes the function's place, or that nobody
> needs it any more.

## The idea

In C++ you write a class, `class MyShip: public VESSEL4`. The simulator calls its functions, and in
them you call functions of the simulator. In an ECS there is no such conversation. A ship is an
*entity*, its properties are *components*, and what it does is written in *systems*, which run at
a chosen place in the schedule.

| In C++ | In the port |
|---|---|
| a class derived from `VESSEL4` | a function that spawns an entity with components; often just a data file |
| a member variable | a component |
| `GetSomething()` | read a component |
| `SetSomething()` | write a component, or send a command |
| `clbkSomething()` | a system at a place in the schedule, or an observer of an event |
| `OBJHANDLE`, `VESSEL*` | `Entity` |
| `THRUSTER_HANDLE`, `DOCKHANDLE`, … | `Entity`, a child of the ship |
| `oapi…()` with a state of the simulation | a resource |
| `dynamic_cast<DeltaGlider*>(v)` | a query for the component `DeltaGlider` |

In a sentence: what a ship *is* moves into data, and what it *does* no longer belongs to it alone.

## Callbacks and the schedule

![One frame in the original and in the port. What a callback does before or after the step, a system does before the phase Forces or after the phase Publish.](../images/app-a-frame.svg)

### Of a ship

`VESSEL2`, and what `VESSEL3` and `VESSEL4` added:

| Callback | In the port |
|---|---|
| `clbkSetClassCaps` | the ship's data file, and a function that spawns it |
| `clbkLoadStateEx`, `clbkSetStateEx` | components with `Deserialize`; a parser for old scenario lines |
| `clbkSaveState` | components with `Serialize` |
| `clbkPostCreation` | an event when the scenario is loaded |
| `clbkPreStep` | a system before `StepPhase::Forces` |
| `clbkPostStep` | a system after `StepPhase::Publish` |
| `clbkGetRadiationForce` | the component `RadiationPressure`, or a system in `StepPhase::Forces` |
| `clbkNavProcess` | a system in the set of the autopilots |
| `clbkRCSMode`, `clbkADCtrlMode`, `clbkNavMode`, `clbkHUDMode`, `clbkMFDMode` | change detection: a query with `Changed<Pilot>` and others |
| `clbkFocusChanged`, `clbkDockEvent` | events `FocusChanged`, `Docked`, `Undocked` |
| `clbkPlaybackEvent` | the recorded command itself (Chapter 8) |
| `clbkAnimate` | a system in `Update` that moves `Transform`s |
| `clbkVisualCreated`, `clbkVisualDestroyed` | an observer for the ship's model; rarely needed |
| `clbkConsumeDirectKey`, `clbkConsumeBufferedKey` | actions of the ship, with keys that the user can change |
| `clbkLoadPanel2D`, `clbkLoadVC`, `clbkLoadGenericCockpit` | the panel description (Chapters 2 and 3) |
| `clbkPanelMouseEvent`, `clbkVCMouseEvent` | the `click` entry of a panel element, or an observer |
| `clbkPanelRedrawEvent`, `clbkVCRedrawEvent` | the `shows` entry, or a system that draws on a canvas |
| `clbkDrawHUD`, `clbkRenderHUD` | a system after the one that draws the HUD |
| `clbkGeneric` | events of your own |
| `clbkLoadPanel` | not planned: the older panels made of bitmaps |

### Of a module

| Callback of `oapi::Module` | In the port |
|---|---|
| `InitModule`, `ExitModule` | `Plugin::build` |
| `clbkSimulationStart`, `clbkSimulationEnd` | the schedules `OnEnter(Flight)` and `OnExit(Flight)` |
| `clbkPreStep`, `clbkPostStep` | as for a ship |
| `clbkTimeJump`, `clbkVesselJump` | the events `DateChanged` and `Moved` |
| `clbkTimeAccChanged`, `clbkPause` | change detection on `Clock` |
| `clbkFocusChanged` | the event `FocusChanged` |
| `clbkNewVessel`, `clbkDeleteVessel` | observers for `Add<Vessel>` and `Remove<Vessel>` |
| `clbkProcessMouse`, `clbkProcessKeyboardImmediate`, `clbkProcessKeyboardBuffered` | Bevy's input, before the actions |

### Of a planet

| Callback of `CELBODY`, `CELBODY2`, `ATMOSPHERE` | In the port |
|---|---|
| `clbkInit` | the configuration file |
| `bEphemeris`, `clbkEphemeris`, `clbkFastEphemeris` | the trait `Ephemeris` with one function for any time |
| `clbkAtmParam`, `clbkConstants`, `clbkParams`, `clbkName` | the trait `Atmosphere` (Volume 3, Chapter 2) |

### Of an instrument

| `MFD`, `MFD2`, `GraphMFD`, `ExternMFD` | In the port |
|---|---|
| `Update` | the trait `Instrument`, function `draw`, which returns a `Sketch` |
| `ButtonLabel`, `ButtonMenu` | `Instrument::buttons` |
| `ConsumeButton`, `ConsumeKeyBuffered`, `ConsumeKeyImmediate` | `Instrument::press`, and `choose` for lists |
| `ReadStatus`, `WriteStatus` | `Instrument::read`; writing is planned |
| `StoreStatus`, `RecallStatus` | not needed: an instrument keeps its state when it is hidden |
| the diagrams of `GraphMFD` | functions of the canvas |
| `ExternMFD` with `clbkUpdate`, `clbkRefreshDisplay`, `clbkRefreshButtons`, `clbkFocusChanged`, `SetVessel` | the same instrument in a window |

## Methods of a ship

The classes `VESSEL` to `VESSEL4`, in the order of the header. Where the last column names a
component, reading it replaces the function that begins with `Get`, and writing it the one with
`Set`.

### Description

| Methods | In the port |
|---|---|
| `Version`, `GetHandle`, `GetEditorModule` | not needed |
| `GetName`, `GetClassName` | `Name`, `VesselClass` |
| `GetFlightModel`, `GetDamageModel` | the resource `Settings` |
| `GetEnableFocus`, `SetEnableFocus` | the component `Pilot`: a ship without it listens to nobody |
| `GetSize`, `SetSize` | `Hull`, field `size` |
| `GetEmptyMass`, `SetEmptyMass` | `Hull`, field `empty_mass` |
| `GetPMI`, `SetPMI` | `Rigid` |
| `GetCrossSections`, `SetCrossSections` | `CrossSections` |
| `GetTouchdownPoint`, `SetTouchdownPoints`, `GetTouchdownPointCount`, `GetCOG_elev` | `TouchdownPoints` |
| `SetSurfaceFrictionCoeff` | `Friction` |
| `GetGravityGradientDamping`, `SetGravityGradientDamping` | a field of `Rigid` |
| `GetClipRadius`, `SetClipRadius`, `SetVisibilityLimit`, `SetAlbedoRGB` | not planned: Bevy computes bounds, and the light of a distant ship comes from its material |

### State

| Methods | In the port |
|---|---|
| `GetStatus`, `GetStatusEx`, `DefSetState`, `DefSetStateEx` | `State`; to move a ship, the command `Place` |
| `GetFlightStatus`, `GroundContact` | the presence of `Landed`; the event `TouchedDown` |
| `GetMass` | `Mass`, the sum over ship and tanks |
| `GetGlobalPos`, `GetGlobalVel`, `GetRelativePos`, `GetRelativeVel` | `State` |
| `GetAngularVel`, `SetAngularVel`, `GetGlobalOrientation`, `SetGlobalOrientation`, `GetRotationMatrix`, `SetRotationMatrix` | `Attitude` |
| `GetAngularAcc`, `GetLinearMoment`, `GetAngularMoment` | `Push`: the force and the torque of a step |
| `OrbitStabilised`, `NonsphericalGravityEnabled` | `Integration` |
| `GetADCtrlMode`, `SetADCtrlMode` | `ControlSurfaces` |
| `ActivateNavmode`, `DeactivateNavmode`, `ToggleNavmode`, `GetNavmodeState`, `GetHoverHoldAltitude`, `SetHoverHoldAltitude` | `Autopilot` |

### Orbit, ground and air

| Methods | In the port |
|---|---|
| `GetGravityRef`, `GetSurfaceRef`, `GetAtmRef` | the relations `Orbits`, `Above` |
| `GetElements`, `SetElements`, `GetSMi`, `GetArgPer`, `GetPeDist`, `GetApDist` | `Elements::from_state`, computed when asked (Volume 1, Chapter 7) |
| `GetAltitude`, `GetPitch`, `GetBank`, `GetYaw`, `GetEquPos`, `GetSurfaceElevation`, `GetSurfaceNormal` | `OverGround` |
| `GetGroundspeed`, `GetGroundspeedVector` | `OverGround` |
| `GetAtmTemperature`, `GetAtmDensity`, `GetAtmPressure`, `GetDynPressure`, `GetMachNumber` | `AirData` |
| `GetAirspeed`, `GetAirspeedVector`, `GetHorizonAirspeedVector`, `GetShipAirspeedVector`, `GetAOA`, `GetSlipAngle` | `AirData` |

### Wings and forces

| Methods | In the port |
|---|---|
| `CreateAirfoil`, `CreateAirfoil2`, `CreateAirfoil3`, `CreateAirfoil4`, `GetAirfoilParam`, `EditAirfoil`, `DelAirfoil`, `ClearAirfoilDefinitions` | child entities with `Airfoil` |
| `CreateControlSurface`, `CreateControlSurface2`, `CreateControlSurface3`, `DelControlSurface`, `ClearControlSurfaceDefinitions`, `SetControlSurfaceLevel`, `GetControlSurfaceLevel` | child entities with `ControlSurface` |
| `CreateVariableDragElement`, `ClearVariableDragElements` | child entities with `DragElement` |
| `GetCW`, `SetCW`, `GetWingAspect`, `SetWingAspect`, `GetWingEffectiveness`, `SetWingEffectiveness`, `GetRotDrag`, `SetRotDrag`, `GetPitchMomentScale`, `SetPitchMomentScale`, `GetYawMomentScale`, `SetYawMomentScale`, `GetTrimScale`, `SetTrimScale`, `SetLiftCoeffFunc` | `SimpleAerodynamics`, the older model |
| `GetLift`, `GetDrag`, `GetSideForce`, `GetWeightVector`, `GetThrustVector`, `GetLiftVector`, `GetDragVector`, `GetSideForceVector`, `GetForceVector`, `GetTorqueVector` | planned: the forces of a step by their causes; today only their sum, `Push` |
| `AddForce` | a system in `StepPhase::Forces` that adds to `Push` |
| `GetCollisionDebugData`, `GetCollisionPointCloud`, `GetCollisionHullIndices`, `IsConvexCollider`, `GetCollisionClearZones`, `GetCollisionClearZoneHullIndices`, `GetCollisionClearZoneHullIndicesByState`, `GetCollisionClearZonesByState`, `GetDockingCollisionDebug`, `GetDockClearCylinderParams` | `Collider`, and lines drawn for developers (Volume 3, Chapter 11) |

### Tanks and engines

| Methods | In the port |
|---|---|
| `CreatePropellantResource`, `DelPropellantResource`, `ClearPropellantResources`, `GetPropellantCount`, `GetPropellantHandleByIndex` | child entities with `Tank` |
| `GetPropellantMaxMass`, `SetPropellantMaxMass`, `GetPropellantMass`, `SetPropellantMass`, `GetPropellantEfficiency`, `SetPropellantEfficiency`, `GetPropellantFlowrate` | fields of `Tank` |
| `GetTotalPropellantMass`, `GetTotalPropellantFlowrate` | sums over the tanks |
| `SetDefaultPropellantResource`, `GetDefaultPropellantResource`, `GetMaxFuelMass`, `SetMaxFuelMass`, `GetFuelMass`, `SetFuelMass`, `GetFuelRate` | not planned: name the tank |
| `CreateThruster`, `DelThruster`, `ClearThrusterDefinitions`, `GetThrusterCount`, `GetThrusterHandleByIndex` | child entities with `Thruster` |
| `GetThrusterResource`, `SetThrusterResource` | the component `FedBy(tank)` |
| `GetThrusterRef`, `SetThrusterRef`, `GetThrusterDir`, `SetThrusterDir`, `GetThrusterMax0`, `SetThrusterMax0`, `GetThrusterMax`, `GetThrusterIsp0`, `GetThrusterIsp`, `SetThrusterIsp`, `GetThrusterMoment`, `GetISP`, `SetISP` | fields and functions of `Thruster` |
| `GetThrusterLevel`, `SetThrusterLevel`, `IncThrusterLevel` | `Throttle` |
| `SetThrusterLevel_SingleStep`, `IncThrusterLevel_SingleStep`, `IncThrusterGroupLevel_SingleStep` | `Throttle::held`, which is cleared after each step |
| `CreateThrusterGroup`, `DelThrusterGroup`, `GetThrusterGroupHandle`, `GetUserThrusterGroupHandleByIndex`, `GetUserThrusterGroupCount`, `GetGroupThrusterCount`, `GetGroupThruster`, `ThrusterGroupDefined` | child entities with `ThrusterGroup`, which has a kind and a list of thrusters |
| `SetThrusterGroupLevel`, `IncThrusterGroupLevel`, `GetThrusterGroupLevel`, `GetManualControlLevel` | `Throttle::lever` of all thrusters of a group |
| `GetAttitudeMode`, `SetAttitudeMode`, `ToggleAttitudeMode`, `GetAttitudeRotLevel`, `SetAttitudeRotLevel`, `GetAttitudeLinLevel`, `SetAttitudeLinLevel` | `Pilot`, with `SmallThrusters` and `Control` |
| `SetNosewheelSteering`, `GetNosewheelSteering`, `SetMaxWheelbrakeForce`, `SetWheelbrakeLevel`, `GetWheelbrakeLevel` | `Wheels` |

### Docking and attachments

| Methods | In the port |
|---|---|
| `CreateDock`, `DelDock`, `ClearDockDefinitions`, `SetDockParams`, `GetDockParams`, `MoveDock`, `DockCount`, `GetDockHandle`, `GetDockIndex`, `SetDockMode` | child entities with `DockingPort` |
| `GetDockStatus`, `DockingStatus` | `DockedTo`, which both ports have |
| `Dock`, `Undock` | the functions `dock` and `undock` |
| `GetProxyDock`, `GetTargetDockAlignment` | `Approach` in `orbiter-core` |
| `GetSupervessel`, `GetSupervesselCG`, `GetSuperstructureCG` | one of the ships leads, and the others have `FliesWith` (Volume 2, Chapter 15) |
| `CreateAttachment`, `DelAttachment`, `ClearAttachments`, `SetAttachmentParams`, `GetAttachmentParams`, `GetAttachmentId`, `AttachmentCount`, `GetAttachmentIndex`, `GetAttachmentHandle` | child entities with `Attachment` |
| `GetAttachmentStatus`, `AttachChild`, `DetachChild` | the component `AttachedTo`, the functions `attach` and `release` |
| `ShiftCentreOfMass`, `ShiftCG` | a command; loads need neither, because mass follows from the parts |

### Radio, lamps and flames

| Methods | In the port |
|---|---|
| `InitNavRadios`, `GetNavCount`, `SetNavChannel`, `GetNavChannel`, `GetNavRecvFreq`, `GetNavSource` | `Receivers` |
| `EnableTransponder`, `SetTransponderChannel`, `GetTransponder`, `EnableIDS`, `SetIDSChannel`, `GetIDS` | `Transponder`; for a port, `Beacon` |
| `AddBeacon`, `DelBeacon`, `ClearBeacons`, `GetBeacon` | child entities with a component for a flashing lamp |
| `AddPointLight`, `AddSpotLight`, `LightEmitterCount`, `GetLightEmitter`, `DelLightEmitter`, `ClearLightEmitters` | Bevy's `PointLight` and `SpotLight` |
| `AddExhaust`, `DelExhaust`, `GetExhaustCount`, `GetExhaustSpec`, `GetExhaustLevel` | `Exhaust`, on the thruster's entity |
| `AddParticleStream`, `AddExhaustStream`, `AddReentryStream`, `DelExhaustStream`, `SetReentryTexture` | `ParticleStream`, `ReentryGlow` (Volume 3, Chapter 16) |

### Models and animations

| Methods | In the port |
|---|---|
| `AddMesh`, `InsertMesh`, `DelMesh`, `ClearMeshes`, `ShiftMesh`, `ShiftMeshes`, `GetMeshOffset`, `GetMeshCount`, `GetMesh`, `GetMeshName` | `Shape`, which names the meshes and their places |
| `GetMeshVisibilityMode`, `SetMeshVisibilityMode` | `VisibleFrom`: outside, cockpit, or both |
| `GetDevMesh`, `GetMeshTemplate`, `CopyMeshFromTemplate`, `MeshModified`, `MeshgroupTransform` | not planned: a mesh is an asset, and its parts are entities |
| `CreateAnimation`, `DelAnimation`, `AddAnimationComponent`, `DelAnimationComponent` | `Shape`, field `animations` |
| `SetAnimation`, `GetAnimation`, `GetAnimPtr` | `AnimationStates` |
| `RegisterAnimation`, `UnregisterAnimation` | not needed |
| the class `AnimState` | `Progress`, with a number between 0 and 1 |

### The pilot and the cockpit

| Methods | In the port |
|---|---|
| `SetCameraOffset`, `GetCameraOffset`, `SetCameraDefaultDirection`, `GetCameraDefaultDirection`, `SetCameraCatchAngle`, `SetCameraRotationRange`, `SetCameraShiftRange`, `SetCameraMovement` | `Hull`, field `seat`; direction and limits are planned |
| `TriggerPanelRedrawArea`, `TriggerRedrawArea` | not needed: what has changed is drawn again |
| `SetPanelBackground`, `SetPanelScaling`, `RegisterPanelMFDGeometry`, `RegisterPanelArea` | the panel description |
| `RegisterMFDMode`, `UnregisterMFDMode` | an instrument with a condition on the ship |

### Coordinates, recording, files

| Methods | In the port |
|---|---|
| `GlobalRot`, `HorizonRot`, `HorizonInvRot`, `Local2Global`, `Global2Local`, `Local2Rel` | functions of `State` and of `OverGround` |
| `Recording`, `Playback`, `RecordEvent` | the resource `Recorder`; every command is recorded by itself |
| `ParseScenarioLineEx` | the reader for scenarios (Volume 1, Chapter 19) |
| `SendBufferedKey` | not planned: send the command instead of the key |

The methods in the group "Obsolete methods" of the header, 30 names such as `SetEngineLevel` and
`AddExhaustRef`, are not planned.

## Functions of the simulator

The functions whose names begin with `oapi`, by the groups of `OrbiterAPI.h`. The prefix is left out
in the table: `GetSimTime` stands for `oapiGetSimTime`.

### Objects

| Functions | In the port |
|---|---|
| `GetObjectByName`, `GetVesselByName`, `GetGbodyByName`, `GetBaseByName` | a query for `Name`, or the resource `ByName` |
| `GetObjectByIndex`, `GetVesselByIndex`, `GetGbodyByIndex`, `GetBaseByIndex`, `GetObjectCount`, `GetVesselCount`, `GetGbodyCount`, `GetBaseCount` | iterate over a query |
| `GetObjectType`, `GetObjectParam`, `IsVessel`, `GetObjectName`, `GetObjectFileName` | the components of the entity |
| `GetGbodyParent`, `GetGbodyChild` | the relation `Orbits` |
| `GetFocusObject`, `SetFocusObject`, `GetFocusInterface`, `GetVesselInterface`, `GetCelbodyInterface` | the resource `Focus` |
| `CreateVessel`, `CreateVesselEx`, `DeleteVessel` | the commands `SpawnVessel` and `RemoveVessel` |
| `GetDisabledCollisionPairCount`, `GetDisabledCollisionPair` | layers of `Collider` |
| `GetBarycentre` | the function of the same name for a system of bodies |

### Reading bodies and ships

| Functions | In the port |
|---|---|
| `GetSize`, `GetMass`, `GetGlobalPos`, `GetGlobalVel`, `GetRelativePos`, `GetRelativeVel` | `Radius`, `Mass`, `State` |
| `GetEmptyMass`, `SetEmptyMass`, `GetFuelMass`, `GetMaxFuelMass`, `GetPropellantHandle`, `GetPropellantMass`, `GetPropellantMaxMass` | `Hull`, `Tank` |
| `GetDockHandle`, `GetDockStatus`, `GetDockOwner`, `SetAutoCapture` | `DockingPort`, `DockedTo` |
| `GetAltitude`, `GetPitch`, `GetBank`, `GetHeading`, `GetEquPos`, `GetGroundspeed`, `GetGroundspeedVector` | `OverGround` |
| `GetAirspeed`, `GetAirspeedVector`, `GetAtm`, `GetInducedDrag`, `GetWaveDrag` | `AirData`; the last two are functions of `orbiter-core` |
| `GetEngineStatus`, `SetEngineLevel`, `GetAttitudeMode`, `SetAttitudeMode`, `ToggleAttitudeMode` | `Throttle`, `Pilot` |
| all of these with `Focus` in their name, such as `GetFocusAltitude` | the same components of the ship in `Focus` |

### Planets, bases and radio

| Functions | In the port |
|---|---|
| `GetPlanetPeriod`, `GetPlanetObliquity`, `GetPlanetTheta`, `GetPlanetObliquityMatrix`, `GetPlanetCurrentRotation` | `Rotation` (Volume 1, Chapter 13) |
| `PlanetHasAtmosphere`, `GetPlanetAtmParams`, `GetPlanetAtmConstants`, `GetWindVector` | `Atmosphere`, `Wind` |
| `GetGroundVector` | a function of `Rotation` |
| `GetPlanetJCoeffCount`, `GetPlanetJCoeff` | `GravityField` |
| `ElevationManager`, `SurfaceElevation`, `SurfaceElevationEx` | `Terrain` (Volume 3, Chapter 8) |
| `GetBasePlanet`, `GetBaseEquPos`, `GetBasePadCount`, `GetBasePadEquPos`, `GetBasePadStatus`, `GetBasePadNav` | `Base`, and child entities with `Pad` |
| `GetNavPos`, `GetNavChannel`, `GetNavFreq`, `GetNavSignal`, `GetNavRange`, `GetNavType`, `GetNavData`, `GetNavDescr`, `NavInRange` | `Transmitter` |

### Time

| Functions | In the port |
|---|---|
| `GetSimTime`, `GetSimStep`, `GetSimMJD`, `Time2MJD`, `GetTimeAcceleration`, `GetPause` | the resource `Clock` |
| `SetSimMJD`, `SetTimeAcceleration`, `SetPause` | the commands `SetDate`, `SetWarp`, `Pause` |
| `GetSysTime`, `GetSysStep`, `GetSysMJD`, `GetFrameRate` | Bevy's `Time<Real>` and its frame statistics |

### Camera

| Functions | In the port |
|---|---|
| `CameraInternal`, `CameraMode`, `CockpitMode`, `CameraTarget`, `VCPosition`, `CameraProxyGbody` | the resource `CameraMode` |
| `CameraGlobalPos`, `CameraGlobalDir`, `CameraRotationMatrix`, `CameraTargetDist`, `CameraAzimuth`, `CameraPolar`, `CameraAperture` | the components of the camera's entity |
| `CameraSetAperture`, `CameraScaleDist`, `CameraRotAzimuth`, `CameraRotPolar`, `CameraSetCockpitDir`, `CameraAttach`, `SetCameraMode`, `MoveGroundCamera` | commands |
| `ExternalCameraControl::clbkPoll` | a system that writes the direction of the head; for head trackers, later |

### Instruments and panels

| Functions | In the port |
|---|---|
| `SetHUDMode`, `GetHUDMode`, `ToggleHUDColour`, `GetHUDIntensity`, `SetHUDIntensity`, `IncHUDIntensity`, `DecHUDIntensity`, `RenderHUD` | the resource `HeadUp` |
| `OpenMFD`, `ToggleMFD_on`, `GetMFDMode`, `SetMFDRefreshIntervalMultiplier`, `BroadcastMFDMessage`, `SendMFDKey`, `RefreshMFDButtons`, `ProcessMFDButton`, `MFDButtonLabel` | the resource `Displays`, with one `Mfd` for each screen |
| `RegisterMFDMode`, `UnregisterMFDMode`, `DisableMFDMode`, `GetMFDModeSpecEx` | planned: `app.register_instrument(…)` |
| `RegisterMFD`, `RegisterExternMFD`, `UnregisterExternMFD`, `RegisterPanelBackground`, `RegisterPanelArea`, `SetPanelNeighbours`, `SetDefNavDisplay`, `SetDefRCSDisplay`, `GetPanelScale`, `GetPanel2DScale`, `SetPanelBlink`, `BltPanelAreaBackground` | the panel description |
| `SwitchPanel`, `SetPanel` | commands |
| `VCRegisterMFD`, `VCRegisterArea`, `VCSetAreaClickmode_Spherical`, `VCSetAreaClickmode_Quadrilateral`, `VCSetNeighbours`, `VCTriggerRedrawArea`, `VCRegisterHUD` | the same description, with places in the cockpit |

### Meshes, pictures and drawing

| Functions | In the port |
|---|---|
| `LoadMesh`, `LoadMeshGlobal`, `GetMeshFilename`, `CreateMesh`, `DeleteMesh` | Bevy's assets, with a loader for `.msh` |
| `GetMeshFlags`, `MeshGroupCount`, `MeshGroup`, `MeshGroupEx`, `AddMeshGroup`, `AddMeshGroupBlock`, `GetMeshGroup`, `EditMeshGroup` | `Assets<Mesh>` |
| `MeshTextureCount`, `GetTextureHandle`, `LoadTexture`, `ReleaseTexture`, `SetTexture` | `Assets<Image>` |
| `MeshMaterialCount`, `MeshMaterial`, `MeshMaterialEx`, `AddMaterial`, `DeleteMaterial`, `SetMaterial`, `SetMaterialEx`, `SetMeshProperty` | `Assets<StandardMaterial>` |
| `RegisterExhaustTexture`, `RegisterReentryTexture`, `RegisterParticleTexture`, `ParticleSetLevelRef` | fields of `Exhaust` and `ParticleStream` |
| `ObjectVisualPtr`, `SetShowGrapplePoints`, `GetShowGrapplePoints` | not needed; a setting |
| `GetSketchpad`, `ReleaseSketchpad`, `CreateFont`, `CreateFontEx`, `ReleaseFont`, `CreatePen`, `ReleasePen`, `CreateBrush`, `ReleaseBrush` | the canvas (Volume 2, Chapter 10) with colors, widths and fonts as values |
| the class `oapi::Sketchpad` | the canvas |
| `CreateSurface`, `CreateSurfaceEx`, `LoadSurfaceEx`, `SaveSurface`, `CreateTextureSurface`, `GetSurfaceSize`, `GetImTextureID`, `DestroySurface`, `ClearSurface`, `SetSurfaceColourKey`, `ClearSurfaceColourKey`, `Blt`, `BeginBltGroup`, `EndBltGroup`, `ColourFill` | not planned: images are assets, and instruments draw on a canvas |
| `GetDC`, `ReleaseDC` | not planned: Windows only |
| the class `oapi::GraphicsClient` | not planned: Bevy is the renderer |

### Transformations

| Functions | In the port |
|---|---|
| `GetRotationMatrix`, `GlobalToLocal`, `LocalToGlobal` | functions of `State` |
| `EquToLocal`, `LocalToEqu`, `EquToGlobal`, `GlobalToEqu`, `Orthodome` | functions of `orbiter-core` |

### Dialogs, keys and text

| Functions | In the port |
|---|---|
| `RegisterLaunchpadItem`, `UnregisterLaunchpadItem`, `FindLaunchpadItem` | a page of settings, from a component that can describe itself |
| `RegisterCustomCmd`, `UnregisterCustomCmd`, `RegisterCustomMenuCmd`, `UnregisterCustomMenuCmd` | `app.register_menu_item(…)` |
| `OpenDialog`, `OpenDialogEx`, `FindDialog`, `CloseDialog`, `GetDialogContext`, `RegisterWindow`, `AddTitleButton`, `GetTitleButtonState`, `SetTitleButtonState`, `DefDialogProc` | a system that draws a window with `egui` |
| `AddNotification`, `OpenHelp`, `OpenLaunchpadHelp` | commands |
| `GetMainMenuVisibilityMode`, `SetMainMenuVisibilityMode`, `GetMainInfoVisibilityMode`, `SetMainInfoVisibilityMode` | settings |
| `OpenInputBox`, `OpenInputBoxEx` | a window with `egui`; for scripts, `proc.wait_input` |
| `SimulateBufferedKey`, `SimulateImmediateKey`, `AcceptDelayedKey` | not planned: send a command |
| `GetKeyState` | Bevy's `ButtonInput<KeyCode>` |
| `CreateAnnotation`, `DelAnnotation`, `AnnotationSetPos`, `AnnotationSetSize`, `AnnotationSetColour`, `AnnotationSetText` | an entity with `Annotation` |

### Files, scripts and the rest

| Functions | In the port |
|---|---|
| `OpenFile`, `CloseFile`, `WriteLine`, the functions `ReadItem_…`, `WriteItem_…`, `ReadScenario_nextline`, `WriteScenario_…` | `serde`; for old files, the parser of Volume 1, Chapter 10 |
| `SaveScenario` | the command `Save` |
| `WriteLog`, `WriteLogV`, `WriteLogError`, `DebugString` | the macros `info!`, `warn!` and `debug!` |
| `CreateInterpreter`, `DelInterpreter`, `ExecScriptCmd`, `AsyncScriptCmd`, `GetLua` | the plugin for scripts (Chapter 11) |
| `Rand`, `GetColour` | a random generator with a seed in the scenario; Bevy's `Color` |
| `Deflate`, `Inflate` | not planned |
| `GetOrbiterVersion`, `GetCmdLine`, `GetViewportSize` | constants of the crate, `Args`, the window |
| `GetModuleVersion`, `GetOrbiterInstance`, `RegisterModule` | not needed |

The remaining functions of the group "Obsolete" are not planned.

## The same ship twice

A ship with one engine, in C++:

```cpp
class Tug: public VESSEL4 {
public:
    Tug(OBJHANDLE h, int fm): VESSEL4(h, fm) {}
    void clbkSetClassCaps(FILEHANDLE cfg) override {
        SetEmptyMass(2000.0);
        SetSize(4.0);
        PROPELLANT_HANDLE tank = CreatePropellantResource(1500.0);
        THRUSTER_HANDLE main =
            CreateThruster(_V(0, 0, -3), _V(0, 0, 1), 2e4, tank, 3000.0);
        CreateThrusterGroup(&main, 1, THGROUP_MAIN);
        AddMesh("tug");
    }
};
```

And as a plan for the port:

```rust
fn spawn_tug(mut commands: Commands) {
    commands.spawn((
        Vessel,
        EmptyMass(2000.0),
        Radius(4.0),
        VesselModel::new("tug"),
        children![
            (Tank::full(1500.0), Name::new("main tank")),
            (
                Thruster {
                    at: DVec3::new(0.0, 0.0, -3.0),
                    direction: DVec3::Z,
                    max_thrust: 2e4,
                    exhaust_velocity: 3000.0,
                },
                ThrusterGroup::Main,
            ),
        ],
    ));
}
```

There is nothing in this function that could not be in a file. That is the point: most ships
will be files, and Rust begins where a ship does something that no other ship does.
