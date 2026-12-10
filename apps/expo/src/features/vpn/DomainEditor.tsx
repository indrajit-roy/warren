import { observer } from "mobx-react-lite";
import { StyleSheet, Text, TextInput, View } from "react-native";
import { vpnStore, type VpnProfile } from "@warren/core/vpn-store";
import { Button } from "../../common/Button";
import { Checkbox } from "../../common/Checkbox";
import { shared, useColors } from "../../common/theme";

export const DomainEditor = observer(function DomainEditor({
  profile,
  onDone,
}: {
  profile: VpnProfile;
  onDone: () => void;
}) {
  const colors = useColors();
  const { id } = profile;
  const submitDomain = () => void vpnStore.addDomain(id, vpnStore.draftFor(id));

  return (
    <View style={styles.editor}>
      <View>
        {profile.domains.map((entry) => (
          <View key={`${entry.source}:${entry.domain}`} testID="vpn-domain" style={shared.line}>
            <Checkbox
              label={`Use ${entry.domain}`}
              value={entry.enabled}
              testID="vpn-domain-check"
              onChange={(enabled) => void vpnStore.setDomainEnabled(id, entry.domain, enabled)}
            >
              <Text
                testID="vpn-domain-name"
                numberOfLines={1}
                style={[shared.body, { color: entry.enabled ? colors.ink : colors.ink2 }]}
              >
                {entry.domain}
              </Text>
            </Checkbox>
            {entry.source === "company" ? (
              <Text testID="vpn-tag" style={[shared.body, { color: colors.ink2 }]}>
                company
              </Text>
            ) : (
              <Button
                label="Remove"
                look="text"
                onPress={() => void vpnStore.removeDomain(id, entry.domain)}
              />
            )}
          </View>
        ))}
      </View>
      <View style={shared.line}>
        <TextInput
          accessibilityLabel={`New domain for ${id}`}
          autoCapitalize="none"
          autoCorrect={false}
          placeholder="example.com"
          placeholderTextColor={colors.ink3}
          testID="vpn-domain-input"
          style={[shared.input, { backgroundColor: colors.fill, color: colors.ink }]}
          value={vpnStore.draftFor(id)}
          onChangeText={(text) => vpnStore.setDraft(id, text)}
          onSubmitEditing={submitDomain}
        />
        <Button label="Add" look="fill" testID="vpn-add-domain" onPress={submitDomain} />
      </View>
      <View style={shared.line}>
        <Button
          label="Reset to company list"
          look="text"
          testID="vpn-reset"
          onPress={() => void vpnStore.resetDomains(id)}
        />
        <View style={shared.grow} />
        <Button label="Done" look="textAccent" onPress={onDone} />
      </View>
    </View>
  );
});

const styles = StyleSheet.create({ editor: { gap: 8, maxWidth: 380 } });
