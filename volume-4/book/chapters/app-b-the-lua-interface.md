# Appendix B · The Lua Interface

This appendix lists the functions that Orbiter offers to scripts, and what our port plans to do
with each of them. Chapter 11 explains how the interface works. The names come from the
registration tables in `Src/Module/LuaScript/LuaInterpreter/` and from `Script/oapi_init.lua`, at
the commit named in `upstream.toml`. There are 603 functions in the tables of the C++ code, and
some thirty more that are written in Lua.

Nothing of it works yet. In the last column, **yes** means that a function will exist under the
same name with the same arguments. Functions that change something send a command, and the change
is visible in the next step, not in the next line. **Later** means after version 1.0, **no** means
that a script gets an error with a sentence that says what to use instead.

## How a script begins

The original runs a script

- typed into the console window or the MFD "Lua Console",
- started by a scenario, with `Script <name>` in its `ENVIRONMENT` block,
- as an instrument, through the plugin ScriptMFD,
- as a ship, with `Module = ScriptVessel` and `Script = <name>` in the ship's configuration.

The port plans all four.

## Global names

Written in Lua, in `oapi_init.lua`:

| Name | What it does | Port |
|---|---|---|
| `PI`, `PI2`, `PI05`, `RAD`, `DEG` | numbers for angles | yes |
| `C0`, `TAUA`, `AU`, `GGRAV`, `G0`, `ATMP`, `ATMD` | constants of nature and of the Earth | yes, with the values of the original |
| `ktable` | letters and digits to key codes | yes |
| `run`, `run_global` | run a file from the folder `Script` | yes |
| `_V`, `_M`, `_R`, `_RGB`, `_COLOUR4` | make a vector, a matrix, a rectangle, a color | yes |
| `Class`, `MFDModule`, `VesselClass`, `register_vesselclass` | objects with inheritance, for instruments and ships | yes |
| `MGROUP_ROTATE`, `MGROUP_TRANSLATE`, `MGROUP_SCALE` | parts of an animation | yes |
| `scenario_lines`, `scenario_line_match` | go through the lines of a scenario | yes |
| `KEYMOD_SHIFT`, `KEYMOD_CONTROL`, `KEYMOD_ALT` | ask for a modifier key | yes |
| `simplecopy` | copy a table | yes |
| `_idle`, `_nbranch` | for internal use | not needed |

Tables of constants, filled by the C++ code: `ADCMODE`, `AIRCTRL`, `AIRCTRL_AXIS`, `ALTMODE`,
`BEACONSHAPE`, `COCKPIT`, `FILE_ACCESS_MODE`, `FONT`, `GRPEDIT`, `HUD`, `HUDMODE`, `IMAGEFORMAT`,
`LIFT`, `MANCTRL`, `MATPROP`, `MESHPROPERTY`, `MESHVIS`, `MFDFLAG`, `MFDID`, `MFDMODE`, `NAVMODE`,
`OAPINOTIF`, `OAPISURFACE`, `OAPI_KEY`, `OAPI_MSG`, `OBJTP`, `PANEL`, `PANEL_MAP`, `PANEL_MOUSE`,
`PANEL_REDRAW`, `PARTICLE`, `PATH_ROOT`, `PRM`, `PROP`, `RCSMODE`, `REFFRAME`, `SKP`, `THGROUP`,
`TRANSMITTER`, `USRINPUT`, `VIS`, and for sounds `DefaultSoundID` and `PlaybackType`. All of them are
planned. The variable `focus` holds the ship that the pilot sits in.

## Waiting: `proc`

| Function | Returns when | Port |
|---|---|---|
| `proc.skip()` | the next frame begins | yes |
| `proc.wait_simtime(t)` | the simulation time is $t$ | yes |
| `proc.wait_simdt(dt)` | $\Delta t$ seconds of simulation have passed | yes |
| `proc.wait_systime(t)`, `proc.wait_sysdt(dt)` | the same with real time | yes, but not in a test with a fixed step |
| `proc.wait_frames(n)` | $n$ frames have passed | yes |
| `proc.wait_ge(f, x)`, `proc.wait_le(f, x)` | `f()` is at least, or at most, $x$ | yes |
| `proc.wait_input(title)` | somebody has typed something | yes |
| `proc.bg(f, …)` | at once; `f` runs beside the script | yes |
| `proc.kill(n)` | at once; stops the script with the number $n$ | yes |

The functions that wait for a time or for frames take another function as an optional argument, and
call it in every frame while they wait. `wait_ge` and `wait_le` pass additional arguments on to
`f`.

## Small tables and objects

| Table or object | Functions | What for | Port |
|-----|----------------|--------|------|
| `vec` | `set`, `add`, `sub`, `mul`, `div`, `dotp`, `crossp`, `length`, `dist`, `unit` | arithmetic with tables `{x=, y=, z=}` | yes |
| `mat` | `identity`, `mul`, `tmul`, `mmul`, `rotm` | 3 × 3 matrices | yes |
| `vessel` | `get_handle`, `get_focushandle`, `get_interface`, `get_focusinterface`, `get_count` | finds a ship and gives an object with the methods of the next section | yes |
| `proc` | `Frameskip` | the pause that everything else in `proc` uses; for internal use | as a coroutine |
| `term` | `out` | writes to the console | yes |
| a note | `set_text`, `set_pos`, `set_size`, `set_colour` | from `oapi.create_annotation` | yes |
| an MFD | `get_size`, `set_title`, `get_defaultpen`, `get_defaultfont`, `invalidate_display`, `invalidate_buttons` | in the callbacks of an instrument | yes |
| a lamp | `get_position`, `set_position`, `get_direction`, `set_direction`, `get_intensity`, `set_intensity`, `get_range`, `set_range`, `get_attenuation`, `set_attenuation`, `get_spotaperture`, `set_spotaperture`, `activate`, `is_active`, `get_visibility`, `set_visibility` | from `v:add_pointlight` and others | yes |
| a sketchpad | `text`, `moveto`, `lineto`, `line`, `rectangle`, `ellipse`, `polygon`, `polyline`, `set_origin`, `set_textalign`, `set_textcolor`, `set_backgroundcolor`, `set_backgroundmode`, `set_pen`, `set_font`, `set_brush`, `get_charsize`, `get_textwidth`, `copy_rect`, `stretch_rect`, `rotate_rect`, `quick_pen`, `quick_brush`, `get_surface`, `set_brightness`, `set_renderparam`, `set_worldtransform2d` | drawing in an MFD or on the HUD | yes, without `copy_rect` and its relatives |
| `bit` | `anyset`, `allset`, `band`, `bor`, `bxor`, `bnot`, `mask`, `lshift`, `rshift`, `arshift`, `rol`, `ror` | operations on the bits of a number | yes |
| vertices | `size`, `extract`, `reset`, `zeroize`, `append`, `copy`, `write`, `view` | a list of corners of a mesh | later |
| indices | `size`, `reset`, `append`, `set`, `get` | a list of triangles | later |
| a beacon | fields only | properties of a flashing light | yes |
| `xrsound` | `create_instance`, `is_present`, `get_version`, `load_wav`, `play_wav`, `stop_wav`, `is_wavplaying`, `set_paused`, `is_paused`, `set_defaultsoundenabled`, `get_defaultsoundenabled`, `set_defaultsoundgroupfolder`, `get_defaultsoundgroupfolder`, `set_pan`, `get_pan`, `set_playbackspeed`, `get_playbackspeed`, `set_playposition`, `get_playposition` | sounds of a ship (Chapter 9) | the same names, with our mixer |

## The simulation: `oapi`

208 functions. Many take a *handle*, which is an object of the simulation that the script cannot
look into. In the port it holds the entity.

| Group | Functions | Port |
|-----|--------------------|--------|
| general | `get_orbiter_version`, `get_viewport_size`, `get_objhandle`, `get_objcount`, `get_objname`, `create_annotation`, `del_annotation`, `get_annotations`, `dbg_out`, `write_log`, `open_help`, `exit`, `open_inputbox`, `receive_input`, `open_inputboxex`, `add_notification`, `del_vessel`, `create_vessel`, `set_focusobject`, `get_rotationmatrix` | yes; `exit` ends the script, not the program, unless a test asks for it |
| textures | `register_exhausttexture`, `register_reentrytexture`, `register_particletexture`, `get_texturehandle`, `load_texture`, `release_texture`, `set_texture`, `create_surface`, `destroy_surface`, `save_surface`, `clear_surface` | yes, by name; no surfaces to draw on outside a sketchpad |
| materials | `set_materialex`, `set_material`, `set_meshproperty` | `set_material` yes; the others describe Direct3D shaders: no |
| virtual cockpit | `VC_trigger_redrawarea`, `VC_set_areaclickmode_quadrilateral`, `VC_set_areaclickmode_spherical`, `VC_register_area`, `VC_set_neighbours`, `VC_registerHUD`, `VC_registermfd`, `cockpit_mode`, `render_hud`, `get_hudintensity`, `set_hudintensity`, `inc_hudintensity`, `dec_hudintensity`, `toggle_hudcolour` | replaced by the panel description (Chapter 2); HUD functions yes |
| time | `get_simtime`, `get_simstep`, `get_systime`, `get_sysstep`, `get_simmjd`, `set_simmjd`, `get_sysmjd`, `time2mjd`, `get_tacc`, `set_tacc`, `get_pause`, `set_pause` | yes; `set_…` as commands |
| menu bar | `get_mainmenuvisibilitymode`, `set_mainmenuvisibilitymode`, `get_maininfovisibilitymode`, `set_maininfovisibilitymode` | no |
| coordinates | `global_to_equ`, `global_to_local`, `local_to_equ`, `equ_to_global`, `orthodome` | yes |
| any body | `get_size`, `get_mass`, `get_globalpos`, `get_globalvel`, `get_relativepos`, `get_relativevel` | yes |
| planets | `get_planetperiod`, `get_planetatmconstants`, `get_objecttype`, `get_gbody`, `get_gbodycount`, `get_gbodyparent`, `get_planetobliquity`, `get_planettheta`, `get_planetobliquitymatrix`, `get_planetcurrentrotation`, `planet_hasatmosphere`, `get_planetatmparams`, `get_groundvector`, `get_windvector`, `get_planetjcoeffcount`, `get_planetjcoeff`, `surface_elevation`, `init_tilecache`, `release_tilecache` | yes; tile caches no |
| ships, by handle | `get_propellanthandle`, `get_propellantmass`, `get_propellantmaxmass`, `get_fuelmass`, `get_maxfuelmass`, `get_emptymass`, `set_emptymass`, `get_altitude`, `get_pitch`, `get_bank`, `get_heading`, `get_groundspeed`, `get_groundspeedvector`, `get_airspeed`, `get_airspeedvector`, `get_shipairspeedvector`, `get_equpos`, `get_atm`, `get_induceddrag`, `get_wavedrag`, `particle_getlevelref` | yes |
| docking | `get_dockhandle`, `get_dockstatus`, `get_dockowner`, `set_autocapture` | yes |
| radio | `get_navpos`, `get_navchannel`, `get_navrange`, `get_navdata`, `get_navsignal`, `get_navtype` | yes |
| camera | `set_cameramode`, `get_cameratarget`, `set_cameratarget`, `get_cameraaperture`, `set_cameraaperture`, `get_cameraglobalpos`, `get_cameraglobaldir`, `move_groundcamera`, `set_cameracockpitdir` | yes, as commands |
| second cameras | `setup_customcamera`, `delete_customcamera`, `customcamera_overlay`, `customcamera_onoff` | later |
| animations | `create_animationcomponent`, `del_animationcomponent` | yes |
| MFDs and HUD | `open_mfd`, `set_hudmode`, `get_hudmode`, `set_panelblink`, `get_mfdmode`, `mfd_buttonlabel`, `disable_mfdmode`, `register_mfd`, `process_mfdbutton`, `send_mfdkey`, `refresh_mfdbuttons`, `toggle_mfdon`, `get_mfdmodespec`, `set_defnavdisplay`, `set_defrcsdisplay` | yes |
| keys | `keydown`, `resetkey`, `simulatebufferedkey`, `simulateimmediatekey`, `acceptdelayedkey`, `get_keystate` | `get_keystate` and `keydown` yes; simulated keys no: a script sends commands |
| files | `openfile`, `closefile`, `savescenario`, `writeline`, `writescenario_string`, `writescenario_int`, `writescenario_float`, `writescenario_vec`, `readscenario_nextline`, `readitem_string`, `readitem_float`, `readitem_int`, `readitem_bool`, `readitem_vec`, `writeitem_string`, `writeitem_float`, `writeitem_int`, `writeitem_bool`, `writeitem_vec` | reading and writing the scenario yes; other files only in the folder of the script |
| utilities | `rand`, `deflate`, `inflate`, `get_color`, `formatvalue` | `rand` with a fixed seed, `formatvalue`, `get_color` yes; packing no |
| drawing | `get_sketchpad`, `release_sketchpad`, `create_font`, `create_pen`, `create_brush`, `release_font`, `release_pen`, `release_brush` | yes |
| copying pictures | `blt`, `blt_panelareabackground` | no; textures and the sketchpad do this |
| panels | `set_panelneighbours` | replaced by the panel description |
| meshes | `load_meshglobal`, `mesh_group`, `create_mesh`, `delete_mesh`, `add_meshgroupblock`, `edit_meshgroup`, `get_meshgroup`, `create_ntvertexarray`, `del_ntvertexarray`, `create_indexarray`, `del_indexarray`, `create_beacon` | loading and moving parts yes; editing single corners later |

## A ship: `v:`

`vessel.get_interface("GL-01")` and `vessel.get_focusinterface()` return an object, called `v` by
habit. It has 276 methods. "Yes" means in this table that the method will work for every ship,
not only for those that are scripts.

| Group | Functions | Port |
|-----|--------------------|--------|
| general | `version`, `get_handle`, `send_bufferedkey`, `register_mfdmode`, `unregister_mfdmode` | yes, except `send_bufferedkey` |
| properties | `get_name`, `get_classname`, `get_flightmodel`, `get_flightstatus`, `get_damagemodel`, `get_enablefocus`, `set_enablefocus`, `get_size`, `set_size`, `get_emptymass`, `set_emptymass`, `get_pmi`, `set_pmi`, `get_crosssections`, `set_crosssections`, `get_gravitygradientdamping`, `set_gravitygradientdamping`, `get_touchdownpointcount`, `get_touchdownpoints`, `set_touchdownpoints`, `set_visibilitylimit`, `get_clipradius`, `set_albedoRGB`, `set_clipradius`, `set_surfacefrictioncoeff` | yes; `set_albedoRGB` and `set_visibilitylimit` no |
| state | `get_mass`, `get_globalpos`, `get_globalvel`, `get_relativepos`, `get_relativevel`, `get_rotationmatrix`, `get_status`, `get_rawstatus`, `defset_status`, `get_angvel`, `set_angvel` | yes |
| orbit | `get_gravityref`, `get_elements`, `get_elementsex`, `set_elements`, `get_progradedir` | yes |
| over the ground | `get_surfaceref`, `get_altitude`, `get_pitch`, `get_bank`, `get_yaw` | yes |
| air | `get_atmref`, `get_atmtemperature`, `get_atmdensity`, `get_atmpressure` | yes |
| flight through air | `get_dynpressure`, `get_machnumber`, `get_airspeed`, `get_airspeedvector`, `get_shipairspeedvector`, `get_horizonairspeedvector`, `get_groundspeed`, `get_groundspeedvector`, `get_aoa`, `get_slipangle` | yes |
| wings and controls | `create_airfoil`, `edit_airfoil`, `del_airfoil`, `create_controlsurface`, `del_controlsurface`, `get_adcmode`, `set_adcmode`, `get_adclevel`, `set_adclevel` | yes |
| older model of drag | `get_cw`, `set_cw`, `get_wingaspect`, `set_wingaspect`, `get_wingeffectiveness`, `set_wingeffectiveness`, `get_rotdrag`, `set_rotdrag`, `get_pitchmomentscale`, `set_pitchmomentscale`, `get_yawmomentscale`, `set_yawmomentscale`, `get_trimscale`, `set_trimscale` | yes: old ships need it |
| forces | `get_lift`, `get_drag`, `get_weightvector`, `get_thrustvector`, `get_liftvector` | yes |
| contact | `is_landed`, `get_groundcontact` | yes |
| tanks | `create_propellantresource`, `set_default_propellantresource`, `del_propellantresource`, `clear_propellantresources`, `get_propellantcount`, `get_propellanthandle`, `get_propellantmaxmass`, `set_propellantmaxmass`, `get_propellantmass`, `set_propellantmass`, `get_totalpropellantmass`, `get_propellantefficiency`, `set_propellantefficiency`, `get_propellantflowrate`, `get_totalpropellantflowrate` | yes |
| engines | `create_thruster`, `del_thruster`, `clear_thrusters`, `get_thrustercount`, `get_thrusterhandle`, `get_thrusterresource`, `set_thrusterresource`, `get_thrusterpos`, `set_thrusterpos`, `get_thrusterdir`, `set_thrusterdir`, `get_thrustermax0`, `set_thrustermax0`, `get_thrustermax`, `get_thrusterisp0`, `get_thrusterisp`, `set_thrusterisp`, `get_thrusterlevel`, `set_thrusterlevel`, `inc_thrusterlevel`, `set_thrusterlevel_singlestep`, `inc_thrusterlevel_singlestep` | yes |
| groups of engines | `create_thrustergroup`, `del_thrustergroup`, `get_thrustergrouphandle`, `get_thrustergrouphandlebyindex`, `get_groupthrustercount`, `get_groupthruster`, `get_thrustergrouplevel`, `set_thrustergrouplevel`, `inc_thrustergrouplevel`, `inc_thrustergrouplevel_singlestep`, `get_manualcontrollevel` | yes |
| attitude control | `get_navmode`, `set_navmode`, `get_rcsmode`, `set_rcsmode` | yes |
| docking ports | `create_dock`, `del_dock`, `clear_dockdefinitions`, `set_dockparams`, `get_dockparams`, `get_dockcount`, `get_dockhandle`, `get_dockstatus`, `dockingstatus`, `undock`, `dock`, `get_proxydock`, `get_dockindex`, `get_targetdockalignment`, `move_dock` | yes |
| attachments | `create_attachment`, `del_attachment`, `clear_attachments`, `set_attachmentparams`, `get_attachmentparams`, `get_attachmentid`, `get_attachmentstatus`, `get_attachmentcount`, `get_attachmentindex`, `get_attachmenthandle`, `attach_child`, `detach_child` | yes |
| radio | `enable_transponder`, `get_transponder`, `set_transponderchannel`, `enable_ids`, `get_ids`, `set_idschannel`, `init_navradios`, `get_navcount`, `set_navchannel`, `get_navchannel`, `get_navsource` | yes |
| flames and smoke | `add_exhaust`, `del_exhaust`, `get_exhaustcount`, `add_exhauststream`, `add_reentrystream`, `del_exhauststream`, `add_particlestream` | yes |
| wheels | `set_nosewheelsteering`, `get_nosewheelsteering`, `set_maxwheelbrakeforce`, `set_wheelbrakelevel`, `get_wheelbrakelevel` | yes |
| lamps | `add_pointlight`, `add_spotlight`, `get_lightemitter`, `get_lightemittercount`, `del_lightemitter`, `clear_lightemitters` | yes |
| beacons | `add_beacon`, `del_beacon`, `clear_beacons` | yes |
| the pilot's view | `get_cameraoffset`, `set_cameraoffset`, `set_cameradefaultdirection`, `get_cameradefaultdirection`, `set_cameracatchangle`, `set_camerarotationrange`, `set_camerashiftrange`, `set_cameramovement` | yes |
| redrawing | `trigger_panelredrawarea`, `trigger_redrawarea` | accepted and ignored: we redraw what has changed |
| meshes | `add_mesh`, `insert_mesh`, `del_mesh`, `clear_meshes`, `get_meshcount`, `shift_mesh`, `shift_meshes`, `get_meshoffset`, `get_devmesh`, `set_mesh_visibility_mode` | yes |
| animations | `create_animation`, `del_animation`, `set_animation`, `get_animation`, `add_animationcomponent`, `del_animationcomponent`, `register_animation`, `unregister_animation` | yes |
| coordinates | `shift_centreofmass`, `shiftCG`, `get_superstructureCG`, `set_rotationmatrix`, `globalrot`, `horizonrot`, `horizoninvrot`, `local2global`, `global2local`, `local2rel` | yes; moving the center of mass by hand is not needed for loads (Chapter 4) |
| others | `get_surfaceelevation`, `get_surfacenormal`, `get_angularacc`, `get_linearmoment`, `get_angularmoment`, `get_globalorientation`, `set_globalorientation`, `get_smi`, `get_argper`, `get_pedist`, `get_apdist`, `get_equpos`, `get_dragvector`, `get_forcevector`, `get_torquevector`, `add_force`, `create_variabledragelement`, `clear_variabledragelements`, `is_orbitstabilised`, `is_nonsphericalgravityenabled`, `toggle_navmode`, `get_hoverholdaltitude`, `set_hoverholdaltitude`, `toggle_RCSmode`, `get_COG_elev`, `parse_scenario_line_ex` | yes |
| recording | `record_event`, `playback` | yes |
| panels | `register_panelarea`, `register_panelmfdgeometry`, `set_panelscaling`, `set_panelbackground` | replaced by the panel description |

## A ship that is a script

If the script of a `ScriptVessel` has functions with these names, the simulator calls them:

| Function | When |
|---|---|
| `clbk_new`, `clbk_destroy` | the ship is created and removed |
| `clbk_setclasscaps` | once, to describe the ship |
| `clbk_loadstateex`, `clbk_savestate` | for lines of the scenario that the simulator does not know |
| `clbk_postcreation` | when all ships exist |
| `clbk_prestep`, `clbk_poststep` | in every step, before and after the motion |
| `clbk_focuschanged`, `clbk_dockevent`, `clbk_playbackevent` | something has happened to the ship |
| `clbk_RCSmode`, `clbk_ADctrlmode`, `clbk_HUDmode`, `clbk_MFDmode`, `clbk_NAVmode` | a mode has changed |
| `clbk_navprocess` | an autopilot is on, to replace it |
| `clbk_animate`, `clbk_visualcreated`, `clbk_visualdestroyed` | for the picture of the ship |
| `clbk_drawHUD`, `clbk_renderHUD` | the head-up display is drawn |
| `clbk_loadgenericcockpit`, `clbk_loadpanel2d`, `clbk_loadVC` | a cockpit is needed |
| `clbk_panelmouseevent`, `clbk_panelredrawevent`, `clbk_VCmouseevent`, `clbk_VCredrawevent` | for the areas of a cockpit |
| `clbk_consumedirectkey`, `clbk_consumebufferedkey` | a key |
| `clbk_getradiationforce` | sunlight pushes on the ship |

The port calls all of them, except those for cockpits, which the panel description replaces, and
`clbk_visualcreated` with its counterpart, which expose the renderer of the original. Appendix A
shows the C++ functions behind the names.

## Which scripts will run?

The scripts that come with the original are the measure: the tests in `Script/Tests`, the three
demos in `Script/Demos`, the four challenges, the Delta-glider's autopilots in `aap.lua`, and
`Script/Atlantis/launch.lua`. The first two have to run without a change before this appendix loses
the sentence "nothing of it works yet".
