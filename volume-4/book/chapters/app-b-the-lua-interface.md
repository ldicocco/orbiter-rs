# Appendix B · The Lua Interface

This appendix lists the functions that Orbiter offers to scripts, and says which of them you find
here. Chapter 11 explains how the interface works. The names come from the registration tables in
`Src/Module/LuaScript/LuaInterpreter/` and from `Script/oapi_init.lua`, at the commit named in
`upstream.toml`. There are 603 functions in the tables of the C++ code, and some thirty more that
are written in Lua.

The last column of each table says what is here: **all** functions of the row, **none**, **all but**
a few, or **only** a few. A function that is here has the same name, the same arguments and the same
results as in the original, and a change counts at once, in the next line of the script. If a
function is missing, a script gets an error that says what it would need. A few of them only change
how something looks. These do nothing, and the script goes on. A test reads this appendix and
compares it with the program.

```text
table     here  missing
oapi       141       68
v          207       85
vi          28        0
vessel       5        0
proc        13        0
term         2        0
vec         10        0
mat          5        0
bit         12        0
together   395      153  (without vi)
```

## How a script begins

The original runs a script

- typed into the console window or the MFD "Lua Console",
- started by a scenario, with `Script <name>` in its `ENVIRONMENT` block,
- as an instrument, through the plugin ScriptMFD,
- as a ship, with `Module = ScriptVessel` and `Script = <name>` in the ship's configuration, or with
  the program itself between `<SCRIPT>` and `</SCRIPT>`.

Here you can type into the window *Terminal*, scenarios can start a script, and ships can be
scripts. There are no instruments that are scripts. On the command line, `--script <name>` starts
one with the flight.

## Global names

Most of them are written in Lua, in `oapi_init.lua`:

| Name | What it does | Here |
|---|---|---|
| `PI`, `PI2`, `PI05`, `RAD`, `DEG` | numbers for angles | all |
| `C0`, `TAUA`, `AU`, `GGRAV`, `G0`, `ATMP`, `ATMD` | constants of nature and of the Earth | all |
| `ktable` | letters and digits to key codes | all |
| `run`, `run_global` | run a file from the folder `Script` | all |
| `help` | writes a text about a subject into the terminal | all |
| `_V`, `_M`, `_R`, `_RGB`, `_COLOUR4` | make a vector, a matrix, a rectangle, a color | all |
| `Class`, `MFDModule`, `VesselClass`, `register_vesselclass` | objects with inheritance, for instruments and ships | all; but nobody calls an `MFDModule` |
| `MGROUP_ROTATE`, `MGROUP_TRANSLATE`, `MGROUP_SCALE` | parts of an animation | all |
| `scenario_lines`, `scenario_line_match` | go through the lines of a scenario | all |
| `KEYMOD_SHIFT`, `KEYMOD_CONTROL`, `KEYMOD_ALT` | ask for a modifier key | all |
| `simplecopy` | copy a table | all |
| `_idle`, `_nbranch` | for internal use | all |

Tables with numbers, filled by the C++ code:

| Name | What it is for | Here |
|---|---|---|
| `ADCMODE`, `AIRCTRL`, `AIRCTRL_AXIS`, `LIFT`, `MANCTRL`, `NAVMODE`, `RCSMODE`, `THGROUP` | steering a ship | all |
| `ALTMODE`, `OBJTP`, `REFFRAME`, `TRANSMITTER`, `PROP` | questions about bodies and ships | all |
| `COCKPIT`, `HUD`, `HUDMODE`, `MFDID`, `MFDMODE`, `MFDFLAG` | the cockpit | all |
| `OAPI_KEY`, `OAPI_MSG`, `USRINPUT`, `OAPINOTIF`, `FILE_ACCESS_MODE`, `PATH_ROOT` | keys, texts and files | all |
| `PANEL`, `PANEL_MAP`, `PANEL_MOUSE`, `PANEL_REDRAW` | cockpits that a script draws | all |
| `FONT`, `IMAGEFORMAT`, `OAPISURFACE`, `SKP`, `PRM` | pictures that a script draws | all |
| `BEACONSHAPE`, `GRPEDIT`, `MATPROP`, `MESHPROPERTY`, `MESHVIS`, `PARTICLE`, `VIS` | the look of a ship | all |
| `DefaultSoundID`, `PlaybackType` | sounds | none |

The variable `focus` holds the ship in which the pilot sits, and changes with it. `V` is the ship in
which the pilot sat when you opened the terminal.

## Waiting: `proc`

| Function | Returns when | Here |
|---|---|---|
| `skip()` | the next step begins | all |
| `wait_simtime(t)` | the simulation time is $t$ | all |
| `wait_simdt(dt)` | $\Delta t$ seconds of simulation have passed | all |
| `wait_systime(t)`, `wait_sysdt(dt)` | the same with real time | all |
| `wait_frames(n)` | $n$ steps have passed | all |
| `wait_ge(f, x)`, `wait_le(f, x)` | `f()` is at least, or at most, $x$ | all |
| `wait_input(title)` | somebody has typed something | all |
| `bg(f, …)` | at once; `f` runs beside the script | all |
| `kill(n)` | at once; stops the job with the number $n$ | all |
| `Frameskip()` | the next step begins; for internal use | all |

The functions that wait for a time or for steps take another function as an optional argument, and
call it in every step while they wait. `wait_ge` and `wait_le` pass additional arguments on to `f`.

## Small tables and objects

| Table | Functions | Here |
|-----|--------------------|--------|
| `vec`: arithmetic with tables `{x=, y=, z=}` | `set`, `add`, `sub`, `mul`, `div`, `dotp`, `crossp`, `length`, `dist`, `unit` | all |
| `mat`: 3 × 3 matrices | `identity`, `mul`, `tmul`, `mmul`, `rotm` | all |
| `vessel`: finds a ship | `get_handle`, `get_focushandle`, `get_interface`, `get_focusinterface`, `get_count` | all |
| `term`: the terminal | `out` | all |
| `bit`: the bits of a number | `anyset`, `allset`, `band`, `bor`, `bxor`, `bnot`, `mask`, `lshift`, `rshift`, `arshift`, `rol`, `ror` | all |

Some functions of the original give objects with functions of their own:

| Object | Functions | Here |
|-----|--------------------|--------|
| a note, from `oapi.create_annotation` | `set_text`, `set_pos`, `set_size`, `set_colour` | all |
| a tile cache | none | all; it is empty, because we keep the tiles anyway |
| an MFD | `get_size`, `set_title`, `get_defaultpen`, `get_defaultfont`, `invalidate_display`, `invalidate_buttons` | none |
| a lamp | `get_position`, `set_position`, `get_direction`, `set_direction`, `get_intensity`, `set_intensity`, `get_range`, `set_range`, `get_attenuation`, `set_attenuation`, `get_spotaperture`, `set_spotaperture`, `activate`, `is_active`, `get_visibility`, `set_visibility` | none |
| a sketchpad | `text`, `moveto`, `lineto`, `line`, `rectangle`, `ellipse`, `polygon`, `polyline`, `set_origin`, `set_textalign`, `set_textcolor`, `set_backgroundcolor`, `set_backgroundmode`, `set_pen`, `set_font`, `set_brush`, `get_charsize`, `get_textwidth`, `copy_rect`, `stretch_rect`, `rotate_rect`, `quick_pen`, `quick_brush`, `get_surface`, `set_brightness`, `set_renderparam`, `set_worldtransform2d` | none |
| vertices | `size`, `extract`, `reset`, `zeroize`, `append`, `copy`, `write`, `view` | none |
| indices | `size`, `reset`, `append`, `set`, `get` | none |
| `xrsound` | `create_instance`, `is_present`, `get_version`, `load_wav`, `play_wav`, `stop_wav`, `is_wavplaying`, `set_paused`, `is_paused`, `set_defaultsoundenabled`, `get_defaultsoundenabled`, `set_defaultsoundgroupfolder`, `get_defaultsoundgroupfolder`, `set_pan`, `get_pan`, `set_playbackspeed`, `get_playbackspeed`, `set_playposition`, `get_playposition` | none |

## The simulation: `oapi`

The original has 208 functions here. Many take a *handle*, which is an object of the simulation that
the script cannot look into.

| Group | Functions | Here |
|-----|--------------------|--------|
| general | `get_orbiter_version`, `get_viewport_size`, `get_objhandle`, `get_objcount`, `get_objname`, `create_annotation`, `del_annotation`, `get_annotations`, `dbg_out`, `write_log`, `open_help`, `exit`, `open_inputbox`, `receive_input`, `open_inputboxex`, `add_notification`, `del_vessel`, `create_vessel`, `set_focusobject`, `get_rotationmatrix` | all but `open_help`, `open_inputboxex`; `exit` ends the script, not the program |
| pictures and textures | `register_exhausttexture`, `register_reentrytexture`, `register_particletexture`, `get_texturehandle`, `load_texture`, `release_texture`, `set_texture`, `create_surface`, `destroy_surface`, `save_surface`, `clear_surface` | none |
| materials | `set_materialex`, `set_material`, `set_meshproperty` | none |
| cockpits | `VC_trigger_redrawarea`, `VC_set_areaclickmode_quadrilateral`, `VC_set_areaclickmode_spherical`, `VC_register_area`, `VC_set_neighbours`, `VC_registerHUD`, `VC_registermfd`, `cockpit_mode`, `render_hud`, `get_hudintensity`, `set_hudintensity`, `inc_hudintensity`, `dec_hudintensity`, `toggle_hudcolour` | only `cockpit_mode`, `toggle_hudcolour`; our cockpits are lists (Chapter 2) |
| time | `get_simtime`, `get_simstep`, `get_systime`, `get_sysstep`, `get_simmjd`, `set_simmjd`, `get_sysmjd`, `time2mjd`, `get_tacc`, `set_tacc`, `get_pause`, `set_pause` | all |
| menu bar | `get_mainmenuvisibilitymode`, `set_mainmenuvisibilitymode`, `get_maininfovisibilitymode`, `set_maininfovisibilitymode` | all but `get_maininfovisibilitymode`, `set_maininfovisibilitymode` |
| coordinates | `global_to_equ`, `global_to_local`, `local_to_equ`, `equ_to_global`, `orthodome` | all |
| any body | `get_size`, `get_mass`, `get_globalpos`, `get_globalvel`, `get_relativepos`, `get_relativevel` | all |
| planets | `get_planetperiod`, `get_planetatmconstants`, `get_objecttype`, `get_gbody`, `get_gbodycount`, `get_gbodyparent`, `get_planetobliquity`, `get_planettheta`, `get_planetobliquitymatrix`, `get_planetcurrentrotation`, `planet_hasatmosphere`, `get_planetatmparams`, `get_groundvector`, `get_windvector`, `get_planetjcoeffcount`, `get_planetjcoeff`, `surface_elevation`, `init_tilecache`, `release_tilecache` | all but `get_planetjcoeffcount`, `get_planetjcoeff`; an object for a tile cache does nothing, we keep the tiles anyway |
| ships, by handle | `get_propellanthandle`, `get_propellantmass`, `get_propellantmaxmass`, `get_fuelmass`, `get_maxfuelmass`, `get_emptymass`, `set_emptymass`, `get_altitude`, `get_pitch`, `get_bank`, `get_heading`, `get_groundspeed`, `get_groundspeedvector`, `get_airspeed`, `get_airspeedvector`, `get_shipairspeedvector`, `get_equpos`, `get_atm`, `get_induceddrag`, `get_wavedrag`, `particle_getlevelref` | all but `particle_getlevelref` |
| docking | `get_dockhandle`, `get_dockstatus`, `get_dockowner`, `set_autocapture` | all |
| radio | `get_navpos`, `get_navchannel`, `get_navrange`, `get_navdata`, `get_navsignal`, `get_navtype` | all |
| camera | `set_cameramode`, `get_cameratarget`, `set_cameratarget`, `get_cameraaperture`, `set_cameraaperture`, `get_cameraglobalpos`, `get_cameraglobaldir`, `move_groundcamera`, `set_cameracockpitdir` | all but `move_groundcamera`, `set_cameracockpitdir` |
| second cameras | `setup_customcamera`, `delete_customcamera`, `customcamera_overlay`, `customcamera_onoff` | none |
| animations | `create_animationcomponent`, `del_animationcomponent` | all |
| MFDs and HUD | `open_mfd`, `set_hudmode`, `get_hudmode`, `set_panelblink`, `get_mfdmode`, `mfd_buttonlabel`, `disable_mfdmode`, `register_mfd`, `process_mfdbutton`, `send_mfdkey`, `refresh_mfdbuttons`, `toggle_mfdon`, `get_mfdmodespec`, `set_defnavdisplay`, `set_defrcsdisplay` | all but `disable_mfdmode`, `register_mfd`, `get_mfdmodespec`, `set_defnavdisplay`, `set_defrcsdisplay` |
| keys | `keydown`, `resetkey`, `simulatebufferedkey`, `simulateimmediatekey`, `acceptdelayedkey`, `get_keystate` | all but `simulateimmediatekey` |
| files | `openfile`, `closefile`, `savescenario`, `writeline`, `writescenario_string`, `writescenario_int`, `writescenario_float`, `writescenario_vec`, `readscenario_nextline`, `readitem_string`, `readitem_float`, `readitem_int`, `readitem_bool`, `readitem_vec`, `writeitem_string`, `writeitem_float`, `writeitem_int`, `writeitem_bool`, `writeitem_vec` | all; they stay in the cage |
| utilities | `rand`, `deflate`, `inflate`, `get_color`, `formatvalue` | all; `rand` rolls the dice of the script (Chapter 11) |
| drawing | `get_sketchpad`, `release_sketchpad`, `create_font`, `create_pen`, `create_brush`, `release_font`, `release_pen`, `release_brush` | none |
| copying pictures | `blt`, `blt_panelareabackground` | none |
| panels | `set_panelneighbours` | none |
| meshes | `load_meshglobal`, `mesh_group`, `create_mesh`, `delete_mesh`, `add_meshgroupblock`, `edit_meshgroup`, `get_meshgroup`, `create_ntvertexarray`, `del_ntvertexarray`, `create_indexarray`, `del_indexarray`, `create_beacon` | none |

One function is only here: `oapi.writescenario_bool`. The original can read a switch from a
scenario, but not write one.

## A ship: `v:`

`vessel.get_interface("GL-01")` and `vessel.get_focusinterface()` return an object, called `v` by
habit. In the original it has 276 methods, and some ships have a few of their own. They work for
every ship, not only for those that are scripts.

| Group | Functions | Here |
|-----|--------------------|--------|
| general | `version`, `get_handle`, `send_bufferedkey`, `register_mfdmode`, `unregister_mfdmode` | all but `register_mfdmode`, `unregister_mfdmode` |
| properties | `get_name`, `get_classname`, `get_flightmodel`, `get_flightstatus`, `get_damagemodel`, `get_enablefocus`, `set_enablefocus`, `get_size`, `set_size`, `get_emptymass`, `set_emptymass`, `get_pmi`, `set_pmi`, `get_crosssections`, `set_crosssections`, `get_gravitygradientdamping`, `set_gravitygradientdamping`, `get_touchdownpointcount`, `get_touchdownpoints`, `set_touchdownpoints`, `set_visibilitylimit`, `get_clipradius`, `set_albedoRGB`, `set_clipradius`, `set_surfacefrictioncoeff` | all but `set_visibilitylimit`, `get_clipradius`, `set_albedoRGB`, `set_clipradius` |
| state | `get_mass`, `get_globalpos`, `get_globalvel`, `get_relativepos`, `get_relativevel`, `get_rotationmatrix`, `get_status`, `get_rawstatus`, `defset_status`, `get_angvel`, `set_angvel` | all |
| orbit | `get_gravityref`, `get_elements`, `get_elementsex`, `set_elements`, `get_progradedir` | all |
| over the ground | `get_surfaceref`, `get_altitude`, `get_pitch`, `get_bank`, `get_yaw` | all |
| air | `get_atmref`, `get_atmtemperature`, `get_atmdensity`, `get_atmpressure` | all |
| flight through air | `get_dynpressure`, `get_machnumber`, `get_airspeed`, `get_airspeedvector`, `get_shipairspeedvector`, `get_horizonairspeedvector`, `get_groundspeed`, `get_groundspeedvector`, `get_aoa`, `get_slipangle` | all |
| wings and controls | `edit_airfoil`, `del_airfoil`, `del_controlsurface`, `get_adcmode`, `set_adcmode`, `get_adclevel`, `set_adclevel` | all but `edit_airfoil`, `del_airfoil`, `del_controlsurface` |
| older model of drag | `get_cw`, `set_cw`, `get_wingaspect`, `set_wingaspect`, `get_wingeffectiveness`, `set_wingeffectiveness`, `get_rotdrag`, `set_rotdrag`, `get_pitchmomentscale`, `set_pitchmomentscale`, `get_yawmomentscale`, `set_yawmomentscale`, `get_trimscale`, `set_trimscale` | only `get_cw`, `set_cw`, `get_rotdrag`, `set_rotdrag`; the others are for ships without airfoils |
| forces | `get_lift`, `get_drag`, `get_weightvector`, `get_thrustvector`, `get_liftvector` | all |
| contact | `is_landed`, `get_groundcontact` | all |
| tanks | `set_default_propellantresource`, `del_propellantresource`, `clear_propellantresources`, `get_propellantcount`, `get_propellanthandle`, `get_propellantmaxmass`, `set_propellantmaxmass`, `get_propellantmass`, `set_propellantmass`, `get_totalpropellantmass`, `get_propellantefficiency`, `set_propellantefficiency`, `get_propellantflowrate`, `get_totalpropellantflowrate` | all but `set_default_propellantresource`, `del_propellantresource`, `clear_propellantresources` |
| engines | `del_thruster`, `clear_thrusters`, `get_thrustercount`, `get_thrusterhandle`, `get_thrusterresource`, `set_thrusterresource`, `get_thrusterpos`, `set_thrusterpos`, `get_thrusterdir`, `set_thrusterdir`, `get_thrustermax0`, `set_thrustermax0`, `get_thrustermax`, `get_thrusterisp0`, `get_thrusterisp`, `set_thrusterisp`, `get_thrusterlevel`, `set_thrusterlevel`, `inc_thrusterlevel`, `set_thrusterlevel_singlestep`, `inc_thrusterlevel_singlestep` | all but `del_thruster`, `clear_thrusters` |
| groups of engines | `del_thrustergroup`, `get_thrustergrouphandle`, `get_thrustergrouphandlebyindex`, `get_groupthrustercount`, `get_groupthruster`, `get_thrustergrouplevel`, `set_thrustergrouplevel`, `inc_thrustergrouplevel`, `inc_thrustergrouplevel_singlestep`, `get_manualcontrollevel` | all but `del_thrustergroup` |
| attitude control | `get_navmode`, `set_navmode`, `get_rcsmode`, `set_rcsmode` | all |
| docking ports | `del_dock`, `clear_dockdefinitions`, `set_dockparams`, `get_dockparams`, `get_dockcount`, `get_dockhandle`, `get_dockstatus`, `dockingstatus`, `undock`, `dock`, `get_proxydock`, `get_dockindex`, `get_targetdockalignment`, `move_dock` | all but `del_dock`, `clear_dockdefinitions` |
| attachments | `del_attachment`, `clear_attachments`, `set_attachmentparams`, `get_attachmentparams`, `get_attachmentid`, `get_attachmentstatus`, `get_attachmentcount`, `get_attachmentindex`, `get_attachmenthandle`, `attach_child`, `detach_child` | all but `del_attachment`, `clear_attachments` |
| radio | `enable_transponder`, `get_transponder`, `set_transponderchannel`, `enable_ids`, `get_ids`, `set_idschannel`, `init_navradios`, `get_navcount`, `set_navchannel`, `get_navchannel`, `get_navsource` | all |
| flames and smoke | `del_exhaust`, `get_exhaustcount`, `add_reentrystream`, `del_exhauststream`, `add_particlestream` | only `get_exhaustcount` |
| wheels | `set_nosewheelsteering`, `get_nosewheelsteering`, `set_maxwheelbrakeforce`, `set_wheelbrakelevel`, `get_wheelbrakelevel` | only `set_wheelbrakelevel`, `get_wheelbrakelevel` |
| lamps | `add_pointlight`, `add_spotlight`, `get_lightemitter`, `get_lightemittercount`, `del_lightemitter`, `clear_lightemitters` | only `get_lightemittercount` |
| beacons | `add_beacon`, `del_beacon`, `clear_beacons` | none |
| the pilot's view | `get_cameraoffset`, `set_cameraoffset`, `set_cameradefaultdirection`, `get_cameradefaultdirection`, `set_cameracatchangle`, `set_camerarotationrange`, `set_camerashiftrange`, `set_cameramovement` | only `get_cameraoffset`, `set_cameraoffset` |
| redrawing | `trigger_panelredrawarea`, `trigger_redrawarea` | none; not necessary: we compare what is shown (Chapter 2) |
| meshes | `insert_mesh`, `del_mesh`, `clear_meshes`, `get_meshcount`, `shift_mesh`, `shift_meshes`, `get_meshoffset`, `get_devmesh`, `set_mesh_visibility_mode` | only `get_meshcount`, `get_meshoffset` |
| animations | `del_animation`, `set_animation`, `get_animation`, `del_animationcomponent`, `register_animation`, `unregister_animation` | only `set_animation`, `get_animation` |
| coordinates | `shift_centreofmass`, `shiftCG`, `get_superstructureCG`, `set_rotationmatrix`, `globalrot`, `horizonrot`, `horizoninvrot`, `local2global`, `global2local`, `local2rel` | all but `shift_centreofmass`, `shiftCG`, `get_superstructureCG` |
| others | `get_surfaceelevation`, `get_surfacenormal`, `get_angularacc`, `get_linearmoment`, `get_angularmoment`, `get_globalorientation`, `set_globalorientation`, `get_smi`, `get_argper`, `get_pedist`, `get_apdist`, `get_equpos`, `get_dragvector`, `get_forcevector`, `get_torquevector`, `add_force`, `create_variabledragelement`, `clear_variabledragelements`, `is_orbitstabilised`, `is_nonsphericalgravityenabled`, `toggle_navmode`, `get_hoverholdaltitude`, `set_hoverholdaltitude`, `toggle_RCSmode`, `get_COG_elev`, `parse_scenario_line_ex` | all but `create_variabledragelement`, `clear_variabledragelements` |
| recording | `record_event`, `playback` | all but `record_event` |
| panels | `register_panelarea`, `register_panelmfdgeometry`, `set_panelscaling`, `set_panelbackground` | none; our panels are lists (Chapter 2) |
| only for the Delta-glider | `Gear`, `Nosecone`, `Hatch`, `Radiator`, `Retro`, `ABrake`, `OLock`, `ILock` | all |
| only for the Shuttle-A | `gear`, `set_attrefmode`, `set_attoffsetmode`, `set_attrefoffset`, `set_attreftgtmode`, `set_atttgtframemode`, `set_atttgtoffset`, `set_adilayout` | all |

Tanks, engines, wings, ports and other parts belong to the plan of a ship. A script can only make
them while it describes its own ship, in `clbk_setclasscaps`. The object there is called `vi` by
habit, and has these functions besides:

| Group | Functions | Here |
|-----|--------------------|--------|
| parts of a new ship | `create_propellantresource`, `create_thruster`, `create_thrustergroup`, `create_airfoil`, `create_controlsurface`, `create_dock`, `create_attachment`, `add_mesh`, `add_exhaust`, `add_exhauststream`, `create_animation`, `add_animationcomponent` | all |

## A ship that is a script

If the script of a `ScriptVessel` has functions with these names, the simulator calls them:

| Function | When | Here |
|---|---|---|
| `clbk_new`, `clbk_destroy` | the ship is created and removed | all |
| `clbk_setclasscaps` | once, to describe the ship | all |
| `clbk_loadstateex`, `clbk_savestate` | for lines of the scenario that the simulator does not know | all |
| `clbk_postcreation` | when all ships exist | all |
| `clbk_prestep`, `clbk_poststep` | in every step, before and after the motion | all |
| `clbk_focuschanged`, `clbk_dockevent`, `clbk_playbackevent` | something has happened to the ship | all but `clbk_playbackevent` |
| `clbk_RCSmode`, `clbk_ADctrlmode`, `clbk_HUDmode`, `clbk_MFDmode`, `clbk_NAVmode` | a mode has changed | all |
| `clbk_navprocess` | an autopilot is on, to replace it | none |
| `clbk_animate`, `clbk_visualcreated`, `clbk_visualdestroyed` | for the picture of the ship | only `clbk_animate` |
| `clbk_drawHUD`, `clbk_renderHUD` | the head-up display is drawn | none |
| `clbk_loadgenericcockpit`, `clbk_loadpanel2d`, `clbk_loadVC` | a cockpit is needed | none |
| `clbk_panelmouseevent`, `clbk_panelredrawevent`, `clbk_VCmouseevent`, `clbk_VCredrawevent` | for the areas of a cockpit | none |
| `clbk_consumedirectkey`, `clbk_consumebufferedkey` | a key | all |
| `clbk_getradiationforce` | sunlight pushes on the ship | none |

If a ship has one of the functions that nobody calls, the terminal says so once. Appendix A shows
the C++ functions behind the names.

## Which scripts run?

All that come with the original and are not instruments: the two tests in `Script/Tests`, the demos
in `Script/Demos`, the four challenges, the tours of 2016, the ball of the Shuttle-A, the
Delta-glider's autopilot in `Script/DG/aap.lua` and that of Atlantis in
`Script/Atlantis/launch.lua`, and the two ships ScriptPB and Quadcopter. The test of the ship
functions runs with one word changed (Chapter 11).
