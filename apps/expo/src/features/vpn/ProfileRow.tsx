import { observer } from "mobx-react-lite";
import { useState } from "react";
import { Pressable, StyleSheet, Text, useWindowDimensions, View } from "react-native";
import Animated from "react-native-reanimated";
import type { Colors } from "@warren/core/tokens";
import type { VpnProfile } from "@warren/core/vpn-store";
import { vpnStore } from "@warren/core/vpn-store";
import type { SwitchPhase } from "../../common/AsyncSwitch";
import { AsyncSwitch } from "../../common/AsyncSwitch";
import { Button } from "../../common/Button";
import { Chevron } from "../../common/Chevron";
import { Collapsible } from "../../common/Collapsible";
import { colorFade } from "../../common/motion";
import { shared } from "../../common/styles";
import { useColors } from "../../common/theme";
import { DomainEditor } from "./DomainEditor";

type StatusKind = VpnProfile["status"]["kind"];

const statusLabels: Record<StatusKind, string> = {
  off: "Off",
  connecting: "Connecting…",
  connected: "Connected",
  failed: "Failed",
};

const switchPhases: Record<StatusKind, SwitchPhase> = {
  off: "idle",
  connecting: "busy",
  connected: "idle",
  failed: "failed",
};

/** Gives the colour of a status. One colour has one meaning in the whole app. */
function statusColor(kind: StatusKind, colors: Colors): string {
  const byKind = {
    off: colors.ink3,
    connecting: colors.warn,
    connected: colors.up,
    failed: colors.down,
  };
  return byKind[kind];
}

/**
 * One profile: a row with the name, status, DNS servers and the connect switch. A press on the
 * row opens the details: the domains (quiet text until "Edit") and removal.
 */
export const ProfileRow = observer(function ProfileRow({ profile }: { profile: VpnProfile }) {
  const colors = useColors();
  const isWide = useWindowDimensions().width > 560;
  const [isOpen, setIsOpen] = useState(false);
  const [isEditing, setIsEditing] = useState(false);
  // The grey block shows only with the pointer over the profile. An open profile has no grey.
  const [isHovered, setIsHovered] = useState(false);
  const { id, status } = profile;
  const isActive = status.kind === "connecting" || status.kind === "connected";
  const enabledDomains = profile.domains.filter((entry) => entry.enabled);
  const offCount = profile.domains.length - enabledDomains.length;
  const color = statusColor(status.kind, colors);

  return (
    <Animated.View
      testID={`vpn-profile:${id}`}
      onPointerEnter={() => setIsHovered(true)}
      onPointerLeave={() => setIsHovered(false)}
      style={[
        styles.profile,
        { backgroundColor: isHovered ? colors.inset : colors.surface },
        colorFade,
      ]}
    >
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={`Details of ${id}`}
        aria-expanded={isOpen}
        onPress={() => setIsOpen(!isOpen)}
        testID="vpn-row"
        style={styles.row}
      >
        <View style={shared.grow}>
          <Text numberOfLines={1} style={[shared.name, { color: colors.ink }]}>
            {id}
          </Text>
          {status.kind === "failed" && (
            <Text numberOfLines={1} style={[shared.small, { color: colors.down }]}>
              {status.reason}
            </Text>
          )}
        </View>
        <View style={[shared.line, styles.statusCell]}>
          <View style={[styles.dot, { backgroundColor: color }]} />
          <Text testID="vpn-status" style={[shared.body, { color }]}>
            {statusLabels[status.kind]}
          </Text>
        </View>
        {isWide && (
          <Text numberOfLines={1} style={[shared.body, styles.dnsCell, { color: colors.ink2 }]}>
            {status.kind === "connected" && profile.dnsServers.length > 0
              ? profile.dnsServers.join(", ")
              : "—"}
          </Text>
        )}
        <AsyncSwitch
          label={`${id} VPN`}
          value={isActive}
          phase={switchPhases[status.kind]}
          onColor={colors.up}
          testID="vpn-connect"
          onChange={() => void (isActive ? vpnStore.disconnect(id) : vpnStore.connect(id))}
        />
        <Chevron isOpen={isOpen} color={colors.ink3} />
      </Pressable>

      <Collapsible isOpen={isOpen}>
        <View style={styles.detail}>
          <View style={styles.detailLine}>
            <Text style={[shared.body, styles.term, { color: colors.ink3 }]}>Domains</Text>
            <View style={shared.grow}>
              {isEditing ? (
                <DomainEditor profile={profile} onDone={() => setIsEditing(false)} />
              ) : (
                <View style={[shared.line, shared.wrap, styles.valueLine]}>
                  <Text
                    style={[
                      shared.body,
                      styles.valueText,
                      { color: enabledDomains.length ? colors.ink2 : colors.ink3 },
                    ]}
                  >
                    {enabledDomains.map((entry) => entry.domain).join(", ") ||
                      "None. No name uses this VPN."}
                    {offCount > 0 && <Text style={{ color: colors.ink3 }}> · {offCount} off</Text>}
                  </Text>
                  <Button
                    label="Edit"
                    look="textAccent"
                    testID="vpn-edit"
                    onPress={() => setIsEditing(true)}
                  />
                </View>
              )}
            </View>
          </View>
          <View style={styles.detailLine}>
            <Text style={[shared.body, styles.term, { color: colors.ink3 }]}>Profile</Text>
            {vpnStore.removalAsked === id ? (
              <View style={[shared.line, shared.wrap, shared.grow, styles.valueLine]}>
                <Text style={[shared.body, { color: colors.ink2 }]}>
                  Remove this profile and its saved keys?
                </Text>
                <Button label="Cancel" look="fill" onPress={() => vpnStore.askRemoval(undefined)} />
                <Button
                  label="Remove"
                  look="danger"
                  onPress={() => void vpnStore.removeProfile(id)}
                />
              </View>
            ) : (
              <View style={[shared.line, shared.grow, styles.valueLine]}>
                <Button
                  label="Remove profile"
                  look="textDanger"
                  disabled={isActive}
                  onPress={() => vpnStore.askRemoval(id)}
                />
                {isActive && (
                  <Text style={[shared.body, { color: colors.ink3 }]}>Disconnect first.</Text>
                )}
              </View>
            )}
          </View>
        </View>
      </Collapsible>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  row: {
    flexDirection: "row",
    alignItems: "center",
    gap: 14,
    minHeight: 42,
    paddingHorizontal: 10,
  },
  profile: { borderRadius: 7 },
  statusCell: { width: 110, gap: 7 },
  dnsCell: { width: 100 },
  dot: { width: 7, height: 7, borderRadius: 4 },
  detail: {
    gap: 12,
    paddingHorizontal: 10,
    paddingTop: 6,
    paddingBottom: 12,
  },
  detailLine: { flexDirection: "row", gap: 12 },
  // Each line of the details is 28 high, so a label is level with the first line of its value.
  term: { width: 84, lineHeight: 28 },
  valueLine: { minHeight: 28, columnGap: 14 },
  valueText: { lineHeight: 20, paddingVertical: 4 },
});
