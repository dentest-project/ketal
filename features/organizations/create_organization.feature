Feature: Create an organization
  Signed in people create organizations, and administrate the ones they create.
  Two organizations cannot have the same name.

  Background:
    Given Alice is registered
    And Alice created the organization "Acme"
    And Bob is registered
    And I am signed in as Bob

  Scenario: Creating an organization
    When I want to create an organization with:
      | name | Globex Corporation |
    Then the answer contains:
      | name | Globex Corporation |
      | slug | globex-corporation |

  Scenario: The creator administrates the organization
    When I want to create an organization with:
      | name | Globex |
    And I want to show the organization with:
      | organization slug | globex |
    Then the answer contains:
      | permissions | admin |

  Scenario: The name is already taken
    When I want to create an organization with:
      | name | Acme |
    Then it fails because the organization already exists

  Scenario: Someone who is not signed in
    Given I am not signed in
    When I want to create an organization with:
      | name | Globex |
    Then I am denied access
