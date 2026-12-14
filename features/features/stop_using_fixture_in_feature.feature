Feature: Stop using a fixture in a feature
  People allowed to write in a project remove fixtures from its draft features. The parameters
  that showed the fixture keep their value as plain content.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Alice created the private project "Shuttle"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And the project "Rocket" has the domain entity "Dentist" with the properties "surname: string"
    And the project "Rocket" has the domain entity "Patient" with the properties "email: string; age: integer?" and the associations "dentist: one Dentist as patients: many"
    And the domain entity "Dentist" has the fixture "Dr Martin" with the values "surname = Martin"
    And the domain entity "Patient" has the fixture "Ada" with the values "email = ada@example.com; age = 36" and the links "dentist = Dr Martin"
    And the domain entity "Patient" has the fixture "Grace" with the values "email = grace@example.com" and the links "dentist = Dr Martin"
    And the project "Shuttle" has the domain entity "Planet"
    And the domain entity "Planet" has the fixture "Mars"
    And "Sign up" has the scenario "Signing up"
    And the project "Rocket" has the given step "the patient {address from Patient's email} signs in"
    And the scenario "Signing up" of "Sign up" uses the step "the patient {address from Patient's email} signs in"
    And the feature "Sign up" uses the fixture "Ada"
    And the feature "Sign up" uses the fixture "Grace"

  Scenario: Stopping using a fixture in a feature
    Given I am signed in as Alice
    When I want to stop using the fixture in the feature with:
      | feature | Sign up |
      | fixture | Ada     |
    Then the answer contains:
      | fixture tables' fixtures | Grace |

  Scenario: The parameters that showed the fixture keep their value
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                              |
      | scenario step | Given the patient {address} signs in |
      | step part     | address                              |
      | fixture       | Ada                                  |
    And I want to stop using the fixture in the feature with:
      | feature | Sign up |
      | fixture | Ada     |
    Then the answer contains:
      | scenarios' steps' params             | ada@example.com |
      | scenarios' steps' params' fixture id | nothing         |

  Scenario: Only fixtures the feature uses can be removed
    Given I am signed in as Alice
    When I want to stop using the fixture in the feature with:
      | feature | Sign up   |
      | fixture | Dr Martin |
    Then it fails because the fixture is not used in the feature

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to stop using the fixture in the feature with:
      | feature | Sign up |
      | fixture | Ada     |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to stop using the fixture in the feature with:
      | feature | Sign up |
      | fixture | Ada     |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to stop using the fixture in the feature with:
      | feature | Sign up |
      | fixture | Ada     |
    Then it fails because the project is archived
